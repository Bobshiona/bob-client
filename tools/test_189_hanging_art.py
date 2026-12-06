#!/usr/bin/env python3
"""Compare hanging-art facts against the locally owned 1.8.9 classes."""
import os, pathlib, subprocess, tempfile, zipfile
JAVA_SOURCE = r"""package oracle;
import java.lang.reflect.*;
public class ArtFacts {
    public static void main(String[] args) throws Exception {
        Class<?> colour = Class.forName("arn");
        Object[] palette = (Object[]) colour.getField("a").get(null);
        System.out.print("{\"palette\":[");
        for (int i = 0; i < palette.length; i++) {
            if (i > 0) System.out.print(",");
            System.out.print(palette[i] == null ? 0 : colour.getField("L").getInt(palette[i]));
        }
        System.out.print("],\"colours\":[");
        for (int i = 0; i < 144; i++) {
            if (i > 0) System.out.print(",");
            System.out.print(i < 4 ? (((i + i / 128) & 1) * 8 + 16) << 24 :
                (Integer) colour.getMethod("a", int.class).invoke(palette[i / 4], i & 3));
        }
        System.out.print("],\"paintings\":[");
        Object[] arts = Class.forName("uq$a").getEnumConstants();
        for (int i = 0; i < arts.length; i++) {
            if (i > 0) System.out.print(",");
            Object art = arts[i];
            Class<?> type = art.getClass();
            System.out.print("[\"" + type.getField("B").get(art) + "\"");
            for (String field : new String[]{"C", "D", "E", "F"})
                System.out.print("," + type.getField(field).getInt(art));
            System.out.print("]");
        }
        System.out.println("]}");
    }
}
"""
ROOT=pathlib.Path(__file__).resolve().parents[1]
def main():
    if subprocess.run(['pgrep','-f','bob-bench-ab.sh'],capture_output=True).stdout.strip():raise SystemExit('A benchmark is running')
    home=pathlib.Path.home()
    version=home/'Library/Application Support/minecraft/versions/1.8.9'
    owned=pathlib.Path(os.environ['HORIZON_189_TEST_JAR']) if 'HORIZON_189_TEST_JAR' in os.environ else next(p for p in version.iterdir() if p.is_file() and zipfile.is_zipfile(p))
    java=pathlib.Path(os.environ.get('HORIZON_189_REFERENCE_JDK','/Library/Java/JavaVirtualMachines/zulu-8.jdk/Contents/Home/bin'))
    libs=home/'Library/Application Support/minecraft/libraries'
    with tempfile.TemporaryDirectory(prefix='bob-hanging-oracle-') as d:
        out=pathlib.Path(d);source=out/'ArtFacts.java';source.write_text(JAVA_SOURCE)
        cp=os.pathsep.join(map(str,[out,owned,*(p for p in libs.rglob('*') if p.is_file() and zipfile.is_zipfile(p))]))
        subprocess.run([str(java/'javac'),'-d',str(out),'-cp',cp,str(source)],check=True)
        facts=subprocess.check_output([str(java/'java'),'-cp',cp,'oracle.ArtFacts'])
        reference=out/'reference.json';reference.write_bytes(facts)
        subprocess.run(['cargo','test','-p','horizon-189-client','owned_hanging_art','--','--ignored','--nocapture'],cwd=ROOT,env=dict(os.environ,BOB_HANGING_REFERENCE=str(reference)),check=True)
    print('HANGING_ART_ORACLE_PASS')
if __name__=='__main__':main()
