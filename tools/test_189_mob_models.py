#!/usr/bin/env python3
"""Compare Rust mob constructors to the owned vanilla 1.8.9 classes, headlessly.

Requires a local MCP 1.8.9 SRG mapping zip (--srg) and Minecraft libraries.
Neither game assets, decompiled source nor mappings are copied into the tree.
"""
import argparse, json, os, pathlib, subprocess, tempfile, zipfile
JAVA_SOURCE = r"""// Development oracle: reads model facts from the user-owned 1.8.9 runtime.
package oracle;
import java.lang.reflect.*;
import java.util.*;
import java.nio.file.*;
import com.google.gson.*;
public class Model189Oracle {
 static Properties names=new Properties();
 static Field field(Object o,String name)throws Exception {
  for(Class<?> c=o.getClass();c!=null;c=c.getSuperclass())for(Field f:c.getDeclaredFields())
   if(names.getProperty(c.getName().replace('.','/')+"/"+f.getName(),f.getName()).equals(name)){f.setAccessible(true);return f;}
  throw new NoSuchFieldException(o.getClass()+" "+name);
 }
 static Object get(Object o,String name)throws Exception{return field(o,name).get(o);}
 static Object typed(Object o,Class<?> component)throws Exception {
  for(Field f:o.getClass().getDeclaredFields())if(f.getType().isArray()&&f.getType().getComponentType()==component){f.setAccessible(true);return f.get(o);}
  throw new NoSuchFieldException("array "+component);
 }
 static Map<String,Object> part(Object p)throws Exception {
  Map<String,Object> r=new LinkedHashMap<>();
  for(String n:new String[]{"rotationPointX","rotationPointY","rotationPointZ","rotateAngleX","rotateAngleY","rotateAngleZ","mirror","showModel","isHidden","textureWidth","textureHeight"})r.put(n,get(p,n));
  List<Object> boxes=new ArrayList<>();
  for(Object b:(List<?>)get(p,"cubeList")){
   Map<String,Object> box=new LinkedHashMap<>();
   for(String n:new String[]{"posX1","posY1","posZ1","posX2","posY2","posZ2"})box.put(n,get(b,n));
   float u=Float.POSITIVE_INFINITY,v=u;
   for(Object q:(Object[])typed(b,Class.forName("bbs")))for(Object vert:(Object[])typed(q,Class.forName("bcg"))){
    u=Math.min(u,((Number)get(vert,"texturePositionX")).floatValue());v=Math.min(v,((Number)get(vert,"texturePositionY")).floatValue());
   }
   double minX=Double.POSITIVE_INFINITY;
   for(Object vert:(Object[])typed(b,Class.forName("bcg")))minX=Math.min(minX,((Number)get(get(vert,"vector3D"),"xCoord")).doubleValue());
   Object firstQuad=((Object[])typed(b,Class.forName("bbs")))[0];
   Object firstVertex=((Object[])typed(firstQuad,Class.forName("bcg")))[0];
   double faceX=((Number)get(get(firstVertex,"vector3D"),"xCoord")).doubleValue();
   box.put("mirror",faceX<(((Number)get(b,"posX1")).doubleValue()+((Number)get(b,"posX2")).doubleValue())*0.5);
   box.put("inflate",((Number)get(b,"posX1")).doubleValue()-minX);
   box.put("u",u*((Number)get(p,"textureWidth")).floatValue());box.put("v",v*((Number)get(p,"textureHeight")).floatValue());boxes.add(box);
  }
  r.put("boxes",boxes);List<Object> children=new ArrayList<>();Object list=get(p,"childModels");
  if(list!=null)for(Object child:(List<?>)list)children.add(part(child));r.put("children",children);return r;
 }
 public static void main(String[] args)throws Exception {
  Path dir=Paths.get(args[0]);try(java.io.Reader rd=Files.newBufferedReader(dir.resolve("fields.properties"))){names.load(rd);}
  Map<String,String> classes=new Gson().fromJson(new String(Files.readAllBytes(dir.resolve("class-map.json")),"UTF-8"),new com.google.gson.reflect.TypeToken<Map<String,String>>(){}.getType());
  Map<String,Object> result=new LinkedHashMap<>();Class<?> renderer=Class.forName("bct");
  for(Map.Entry<String,String> entry:classes.entrySet()){
   if(!entry.getKey().contains("/model/"))continue;Class<?> cls=Class.forName(entry.getValue());Object model=null;
   Constructor<?>[] cs=cls.getConstructors();Arrays.sort(cs,Comparator.comparingInt(Constructor::getParameterCount));
   for(Constructor<?> c:cs){Object[] a=new Object[c.getParameterCount()];boolean okay=true;Class<?>[] types=c.getParameterTypes();
    for(int i=0;i<a.length;i++){Class<?> t=types[i];if(t==float.class)a[i]=0f;else if(t==int.class)a[i]=64;else if(t==boolean.class)a[i]=false;else okay=false;}
    if(okay){model=c.newInstance(a);break;}
   }
   if(model==null)continue;Map<String,Object> parts=new LinkedHashMap<>();
   for(Class<?> c=cls;c!=null;c=c.getSuperclass())for(Field f:c.getDeclaredFields()){
    if(Modifier.isStatic(f.getModifiers()))continue;f.setAccessible(true);Object value=f.get(model);String n=names.getProperty(c.getName().replace('.','/')+"/"+f.getName(),f.getName());
    if(renderer.isInstance(value))parts.put(n,part(value));
    if(value!=null&&value.getClass().isArray()&&renderer.isAssignableFrom(value.getClass().getComponentType())){List<Object> a=new ArrayList<>();for(Object p:(Object[])value)a.add(p==null?null:part(p));parts.put(n,a);}
   }
   result.put(entry.getKey().substring(entry.getKey().lastIndexOf('/')+1),parts);
  }
  Class<?> cart=Class.forName("va");
  for(Field f:cart.getDeclaredFields())if(Modifier.isStatic(f.getModifiers())&&f.getType()==int[][][].class){f.setAccessible(true);result.put("MinecartRails",f.get(null));}
  System.out.println(new GsonBuilder().setPrettyPrinting().create().toJson(result));
 }
}
"""

ROOT=pathlib.Path(__file__).resolve().parents[1]
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--srg',type=pathlib.Path)
    args=parser.parse_args()
    home=pathlib.Path.home()
    version=home/'Library/Application Support/minecraft/versions/1.8.9'
    jar=pathlib.Path(os.environ['HORIZON_189_TEST_JAR']) if 'HORIZON_189_TEST_JAR' in os.environ else next(p for p in version.iterdir() if p.is_file() and zipfile.is_zipfile(p))
    mappings=args.srg or next(home.glob('.gradle/caches/modules-2/files-2.1/de.oceanlabs.mcp/mcp/1.8.9/*/mcp-1.8.9-srg.zip'),None)
    if not mappings:raise SystemExit('Provide local mappings with --srg')
    if subprocess.run(['pgrep','-f','bob-bench-ab.sh'],capture_output=True).stdout.strip():raise SystemExit('A quiet benchmark is running; retry after it ends')
    java=pathlib.Path(os.environ.get('HORIZON_189_REFERENCE_JDK','/Library/Java/JavaVirtualMachines/zulu-8.jdk/Contents/Home/bin'))
    wanted=['ModelArmorStandArmor','ModelArmorStand','ModelIronGolem','ModelSnowMan','ModelWitch','ModelCow','ModelOcelot','ModelRabbit','ModelSquid','ModelHorse','ModelBoat','ModelMinecart']
    rows=zipfile.ZipFile(mappings).read('joined.srg').decode().splitlines()
    classes={r.split()[2]:r.split()[1] for r in rows if r.startswith('CL: ')}
    # Oracle fields are accessed by SRG names, stable for this exact version.
    fields={r.split()[1]:r.split()[2].split('/')[-1] for r in rows if r.startswith('FD: ')}
    named=next(home.glob('.gradle/caches/essential-loom/1.8.9/*/mappings-srg-named.srg'),None)
    if not named:raise SystemExit('Local SRG-to-named model mappings are required')
    rename={r.split()[1].split('/')[-1]:r.split()[2].split('/')[-1] for r in named.read_text().splitlines() if r.startswith('FD: ')}
    with tempfile.TemporaryDirectory(prefix='bob-mob-oracle-') as scratch:
        out=pathlib.Path(scratch)
        (out/'fields.properties').write_text('\n'.join(k+'='+rename.get(v,v) for k,v in fields.items()))
        (out/'class-map.json').write_text(json.dumps({k:v for k,v in classes.items() if k.rsplit('/',1)[-1] in wanted}))
        libraries=home/'Library/Application Support/minecraft/libraries'
        cp=os.pathsep.join(map(str,[out,jar,*(p for p in libraries.rglob('*') if p.is_file() and zipfile.is_zipfile(p))]))
        source=out/'Model189Oracle.java'
        source.write_text(JAVA_SOURCE)
        subprocess.run([str(java/'javac'),'-d',str(out),'-cp',cp,str(source)],check=True)
        reference=subprocess.check_output([str(java/'java'),'-Djava.awt.headless=true','-cp',cp,'oracle.Model189Oracle',str(out)])
        (out/'reference.json').write_bytes(reference)
        env=dict(os.environ,BOB_MOB_REFERENCE=str(out/'reference.json'))
        subprocess.run(['cargo','test','-p','horizon-189-client','owned_model_constructors','--','--ignored','--nocapture'],cwd=ROOT,env=env,check=True)
    print('MOB_CONSTRUCTORS_PASS')
if __name__=='__main__':main()
