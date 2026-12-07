//! Box facts transcribed from owned vanilla 1.8.9 Model* constructors.
//! The private javap/constructor oracle is documented in HANDOFF 165.
use super::{Cuboid, Node};

// ModelArmorStand.<init> (vanilla 1.8.9).
pub(super) const ARMOR_STAND_STAND_RIGHT_SIDE: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 16.0,
        v: 0.0,
        origin: [-3.0, 3.0, -1.0],
        size: [2, 7, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_STAND_LEFT_SIDE: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 48.0,
        v: 16.0,
        origin: [1.0, 3.0, -1.0],
        size: [2, 7, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_STAND_WAIST: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 48.0,
        origin: [-4.0, 10.0, -1.0],
        size: [8, 2, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_STAND_BASE: Node = Node {
    point: [0.0, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 32.0,
        origin: [-6.0, 11.0, -6.0],
        size: [12, 1, 12],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_HEAD: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-1.0, -7.0, -1.0],
        size: [2, 7, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_BODY: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 26.0,
        origin: [-6.0, 0.0, -1.5],
        size: [12, 3, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_RIGHT_ARM: Node = Node {
    point: [-5.0, 2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 24.0,
        v: 0.0,
        origin: [-2.0, -2.0, -1.0],
        size: [2, 12, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_LEFT_ARM: Node = Node {
    point: [5.0, 2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 32.0,
        v: 16.0,
        origin: [0.0, -2.0, -1.0],
        size: [2, 12, 2],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_RIGHT_LEG: Node = Node {
    point: [-1.9, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 8.0,
        v: 0.0,
        origin: [-1.0, 0.0, -1.0],
        size: [2, 11, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_BIPED_LEFT_LEG: Node = Node {
    point: [1.9, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 40.0,
        v: 16.0,
        origin: [-1.0, 0.0, -1.0],
        size: [2, 11, 2],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};

// ModelArmorStandArmor.<init> (vanilla 1.8.9).
pub(super) const ARMOR_STAND_ARMOR_BIPED_HEAD: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-4.0, -8.0, -4.0],
        size: [8, 8, 8],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_ARMOR_BIPED_BODY: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 16.0,
        v: 16.0,
        origin: [-4.0, 0.0, -2.0],
        size: [8, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_ARMOR_BIPED_RIGHT_ARM: Node = Node {
    point: [-5.0, 2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 40.0,
        v: 16.0,
        origin: [-3.0, -2.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_ARMOR_BIPED_LEFT_ARM: Node = Node {
    point: [5.0, 2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 40.0,
        v: 16.0,
        origin: [-1.0, -2.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_ARMOR_BIPED_RIGHT_LEG: Node = Node {
    point: [-1.9, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const ARMOR_STAND_ARMOR_BIPED_LEFT_LEG: Node = Node {
    point: [1.9, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};

// ModelIronGolem.<init> (vanilla 1.8.9).
pub(super) const IRON_GOLEM_IRON_GOLEM_HEAD: Node = Node {
    point: [0.0, -7.0, -2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-4.0, -12.0, -5.5],
            size: [8, 10, 8],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 24.0,
            v: 0.0,
            origin: [-1.0, -5.0, -7.5],
            size: [2, 4, 2],
            inflate: 0.0,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const IRON_GOLEM_IRON_GOLEM_BODY: Node = Node {
    point: [0.0, -7.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 0.0,
            v: 40.0,
            origin: [-9.0, -2.0, -6.0],
            size: [18, 12, 11],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 0.0,
            v: 70.0,
            origin: [-4.5, 10.0, -3.0],
            size: [9, 5, 6],
            inflate: 0.5,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const IRON_GOLEM_IRON_GOLEM_RIGHT_ARM: Node = Node {
    point: [0.0, -7.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 21.0,
        origin: [-13.0, -2.5, -3.0],
        size: [4, 30, 6],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const IRON_GOLEM_IRON_GOLEM_LEFT_ARM: Node = Node {
    point: [0.0, -7.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 58.0,
        origin: [9.0, -2.5, -3.0],
        size: [4, 30, 6],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const IRON_GOLEM_IRON_GOLEM_LEFT_LEG: Node = Node {
    point: [-4.0, 11.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 37.0,
        v: 0.0,
        origin: [-3.5, -3.0, -3.0],
        size: [6, 16, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const IRON_GOLEM_IRON_GOLEM_RIGHT_LEG: Node = Node {
    point: [5.0, 11.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 0.0,
        origin: [-3.5, -3.0, -3.0],
        size: [6, 16, 5],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};

// ModelSnowMan.<init> (vanilla 1.8.9).
pub(super) const SNOW_MAN_BODY: Node = Node {
    point: [0.0, 13.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-5.0, -10.0, -5.0],
        size: [10, 10, 10],
        inflate: -0.5,
        mirror: false,
    }],
    children: &[],
};
pub(super) const SNOW_MAN_BOTTOM_BODY: Node = Node {
    point: [0.0, 24.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 36.0,
        origin: [-6.0, -12.0, -6.0],
        size: [12, 12, 12],
        inflate: -0.5,
        mirror: false,
    }],
    children: &[],
};
pub(super) const SNOW_MAN_HEAD: Node = Node {
    point: [0.0, 4.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-4.0, -8.0, -4.0],
        size: [8, 8, 8],
        inflate: -0.5,
        mirror: false,
    }],
    children: &[],
};
pub(super) const SNOW_MAN_RIGHT_HAND: Node = Node {
    point: [0.0, 6.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 32.0,
        v: 0.0,
        origin: [-1.0, 0.0, -1.0],
        size: [12, 2, 2],
        inflate: -0.5,
        mirror: false,
    }],
    children: &[],
};
pub(super) const SNOW_MAN_LEFT_HAND: Node = Node {
    point: [0.0, 6.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 32.0,
        v: 0.0,
        origin: [-1.0, 0.0, -1.0],
        size: [12, 2, 2],
        inflate: -0.5,
        mirror: false,
    }],
    children: &[],
};

// ModelWitch.<init> (vanilla 1.8.9).
pub(super) const WITCH_WITCH_HAT: Node = Node {
    point: [-5.0, -10.03125, -5.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 64.0,
        origin: [0.0, 0.0, 0.0],
        size: [10, 2, 10],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[Node {
        point: [1.75, -4.0, 2.0],
        angles: [-0.05235988, 0.0, 0.02617994],
        cubes: &[Cuboid {
            u: 0.0,
            v: 76.0,
            origin: [0.0, 0.0, 0.0],
            size: [7, 4, 7],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[Node {
            point: [1.75, -4.0, 2.0],
            angles: [-0.10471976, 0.0, 0.05235988],
            cubes: &[Cuboid {
                u: 0.0,
                v: 87.0,
                origin: [0.0, 0.0, 0.0],
                size: [4, 4, 4],
                inflate: 0.0,
                mirror: false,
            }],
            children: &[Node {
                point: [1.75, -2.0, 2.0],
                angles: [-0.20943952, 0.0, 0.10471976],
                cubes: &[Cuboid {
                    u: 0.0,
                    v: 95.0,
                    origin: [0.0, 0.0, 0.0],
                    size: [1, 2, 1],
                    inflate: 0.25,
                    mirror: false,
                }],
                children: &[],
            }],
        }],
    }],
};
pub(super) const WITCH_VILLAGER_HEAD: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-4.0, -10.0, -4.0],
        size: [8, 10, 8],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[
        Node {
            point: [0.0, -2.0, 0.0],
            angles: [0.0, 0.0, 0.0],
            cubes: &[Cuboid {
                u: 24.0,
                v: 0.0,
                origin: [-1.0, -1.0, -6.0],
                size: [2, 4, 2],
                inflate: 0.0,
                mirror: false,
            }],
            children: &[Node {
                point: [0.0, -2.0, 0.0],
                angles: [0.0, 0.0, 0.0],
                cubes: &[Cuboid {
                    u: 0.0,
                    v: 0.0,
                    origin: [0.0, 3.0, -6.75],
                    size: [1, 1, 1],
                    inflate: -0.25,
                    mirror: false,
                }],
                children: &[],
            }],
        },
        Node {
            point: [-5.0, -10.03125, -5.0],
            angles: [0.0, 0.0, 0.0],
            cubes: &[Cuboid {
                u: 0.0,
                v: 64.0,
                origin: [0.0, 0.0, 0.0],
                size: [10, 2, 10],
                inflate: 0.0,
                mirror: false,
            }],
            children: &[Node {
                point: [1.75, -4.0, 2.0],
                angles: [-0.05235988, 0.0, 0.02617994],
                cubes: &[Cuboid {
                    u: 0.0,
                    v: 76.0,
                    origin: [0.0, 0.0, 0.0],
                    size: [7, 4, 7],
                    inflate: 0.0,
                    mirror: false,
                }],
                children: &[Node {
                    point: [1.75, -4.0, 2.0],
                    angles: [-0.10471976, 0.0, 0.05235988],
                    cubes: &[Cuboid {
                        u: 0.0,
                        v: 87.0,
                        origin: [0.0, 0.0, 0.0],
                        size: [4, 4, 4],
                        inflate: 0.0,
                        mirror: false,
                    }],
                    children: &[Node {
                        point: [1.75, -2.0, 2.0],
                        angles: [-0.20943952, 0.0, 0.10471976],
                        cubes: &[Cuboid {
                            u: 0.0,
                            v: 95.0,
                            origin: [0.0, 0.0, 0.0],
                            size: [1, 2, 1],
                            inflate: 0.25,
                            mirror: false,
                        }],
                        children: &[],
                    }],
                }],
            }],
        },
    ],
};
pub(super) const WITCH_VILLAGER_BODY: Node = Node {
    point: [0.0, 0.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 16.0,
            v: 20.0,
            origin: [-4.0, 0.0, -3.0],
            size: [8, 12, 6],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 0.0,
            v: 38.0,
            origin: [-4.0, 0.0, -3.0],
            size: [8, 18, 6],
            inflate: 0.5,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const WITCH_VILLAGER_ARMS: Node = Node {
    point: [0.0, 2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 44.0,
            v: 22.0,
            origin: [-8.0, -2.0, -2.0],
            size: [4, 8, 4],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 44.0,
            v: 22.0,
            origin: [4.0, -2.0, -2.0],
            size: [4, 8, 4],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 40.0,
            v: 38.0,
            origin: [-4.0, 2.0, -2.0],
            size: [8, 4, 4],
            inflate: 0.0,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const WITCH_RIGHT_VILLAGER_LEG: Node = Node {
    point: [-2.0, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 22.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const WITCH_LEFT_VILLAGER_LEG: Node = Node {
    point: [2.0, 12.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 22.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: true,
    }],
    children: &[],
};
pub(super) const WITCH_VILLAGER_NOSE: Node = Node {
    point: [0.0, -2.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 24.0,
        v: 0.0,
        origin: [-1.0, -1.0, -6.0],
        size: [2, 4, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[Node {
        point: [0.0, -2.0, 0.0],
        angles: [0.0, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [0.0, 3.0, -6.75],
            size: [1, 1, 1],
            inflate: -0.25,
            mirror: false,
        }],
        children: &[],
    }],
};

// ModelCow.<init> (vanilla 1.8.9).
pub(super) const COW_HEAD: Node = Node {
    point: [0.0, 4.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-4.0, -4.0, -6.0],
            size: [8, 8, 6],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 22.0,
            v: 0.0,
            origin: [-5.0, -5.0, -4.0],
            size: [1, 3, 1],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 22.0,
            v: 0.0,
            origin: [4.0, -5.0, -4.0],
            size: [1, 3, 1],
            inflate: 0.0,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const COW_BODY: Node = Node {
    point: [0.0, 5.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 18.0,
            v: 4.0,
            origin: [-6.0, -10.0, -7.0],
            size: [12, 18, 10],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 52.0,
            v: 0.0,
            origin: [-2.0, 2.0, -8.0],
            size: [4, 6, 1],
            inflate: 0.0,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const COW_LEG1: Node = Node {
    point: [-4.0, 12.0, 7.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const COW_LEG2: Node = Node {
    point: [4.0, 12.0, 7.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const COW_LEG3: Node = Node {
    point: [-4.0, 12.0, -6.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const COW_LEG4: Node = Node {
    point: [4.0, 12.0, -6.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 16.0,
        origin: [-2.0, 0.0, -2.0],
        size: [4, 12, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};

// ModelOcelot.<init> (vanilla 1.8.9).
pub(super) const OCELOT_OCELOT_BACK_LEFT_LEG: Node = Node {
    point: [1.1, 18.0, 5.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 8.0,
        v: 13.0,
        origin: [-1.0, 0.0, 1.0],
        size: [2, 6, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_BACK_RIGHT_LEG: Node = Node {
    point: [-1.1, 18.0, 5.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 8.0,
        v: 13.0,
        origin: [-1.0, 0.0, 1.0],
        size: [2, 6, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_FRONT_LEFT_LEG: Node = Node {
    point: [1.2, 13.8, -5.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 40.0,
        v: 0.0,
        origin: [-1.0, 0.0, 0.0],
        size: [2, 10, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_FRONT_RIGHT_LEG: Node = Node {
    point: [-1.2, 13.8, -5.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 40.0,
        v: 0.0,
        origin: [-1.0, 0.0, 0.0],
        size: [2, 10, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_TAIL: Node = Node {
    point: [0.0, 15.0, 8.0],
    angles: [0.9, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 15.0,
        origin: [-0.5, 0.0, 0.0],
        size: [1, 8, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_TAIL2: Node = Node {
    point: [0.0, 20.0, 14.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 4.0,
        v: 15.0,
        origin: [-0.5, 0.0, 0.0],
        size: [1, 8, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const OCELOT_OCELOT_HEAD: Node = Node {
    point: [0.0, 15.0, -9.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[
        Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-2.5, -2.0, -3.0],
            size: [5, 4, 5],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 0.0,
            v: 24.0,
            origin: [-1.5, 0.0, -4.0],
            size: [3, 2, 2],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 0.0,
            v: 10.0,
            origin: [-2.0, -3.0, 0.0],
            size: [1, 1, 2],
            inflate: 0.0,
            mirror: false,
        },
        Cuboid {
            u: 6.0,
            v: 10.0,
            origin: [1.0, -3.0, 0.0],
            size: [1, 1, 2],
            inflate: 0.0,
            mirror: false,
        },
    ],
    children: &[],
};
pub(super) const OCELOT_OCELOT_BODY: Node = Node {
    point: [0.0, 12.0, -10.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 20.0,
        v: 0.0,
        origin: [-2.0, 3.0, -8.0],
        size: [4, 16, 6],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};

// ModelRabbit.<init> (vanilla 1.8.9).
pub(super) const RABBIT_RABBIT_LEFT_FOOT: Node = Node {
    point: [3.0, 17.5, 3.7],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 26.0,
        v: 24.0,
        origin: [-1.0, 5.5, -3.7],
        size: [2, 1, 7],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_RIGHT_FOOT: Node = Node {
    point: [-3.0, 17.5, 3.7],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 8.0,
        v: 24.0,
        origin: [-1.0, 5.5, -3.7],
        size: [2, 1, 7],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_LEFT_THIGH: Node = Node {
    point: [3.0, 17.5, 3.7],
    angles: [-0.34906584, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 30.0,
        v: 15.0,
        origin: [-1.0, 0.0, 0.0],
        size: [2, 4, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_RIGHT_THIGH: Node = Node {
    point: [-3.0, 17.5, 3.7],
    angles: [-0.34906584, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 16.0,
        v: 15.0,
        origin: [-1.0, 0.0, 0.0],
        size: [2, 4, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_BODY: Node = Node {
    point: [0.0, 19.0, 8.0],
    angles: [-0.34906584, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-3.0, -2.0, -10.0],
        size: [6, 5, 10],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_LEFT_ARM: Node = Node {
    point: [3.0, 17.0, -1.0],
    angles: [-0.17453292, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 8.0,
        v: 15.0,
        origin: [-1.0, 0.0, -1.0],
        size: [2, 7, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_RIGHT_ARM: Node = Node {
    point: [-3.0, 17.0, -1.0],
    angles: [-0.17453292, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 15.0,
        origin: [-1.0, 0.0, -1.0],
        size: [2, 7, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_HEAD: Node = Node {
    point: [0.0, 16.0, -1.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 32.0,
        v: 0.0,
        origin: [-2.5, -4.0, -5.0],
        size: [5, 4, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_RIGHT_EAR: Node = Node {
    point: [0.0, 16.0, -1.0],
    angles: [0.0, -0.2617994, 0.0],
    cubes: &[Cuboid {
        u: 52.0,
        v: 0.0,
        origin: [-2.5, -9.0, -1.0],
        size: [2, 5, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_LEFT_EAR: Node = Node {
    point: [0.0, 16.0, -1.0],
    angles: [0.0, 0.2617994, 0.0],
    cubes: &[Cuboid {
        u: 58.0,
        v: 0.0,
        origin: [0.5, -9.0, -1.0],
        size: [2, 5, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_TAIL: Node = Node {
    point: [0.0, 20.0, 7.0],
    angles: [-0.3490659, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 52.0,
        v: 6.0,
        origin: [-1.5, -1.5, 0.0],
        size: [3, 3, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const RABBIT_RABBIT_NOSE: Node = Node {
    point: [0.0, 16.0, -1.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 32.0,
        v: 9.0,
        origin: [-0.5, -2.5, -5.5],
        size: [1, 1, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};

// ModelSquid.<init> (vanilla 1.8.9).
pub(super) const SQUID_SQUID_BODY: Node = Node {
    point: [0.0, 8.0, 0.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-6.0, -8.0, -6.0],
        size: [12, 16, 12],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const SQUID_SQUID_TENTACLES: &[Node] = &[
    Node {
        point: [5.0, 15.0, 0.0],
        angles: [0.0, 1.5707964, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [3.535534, 15.0, 3.535534],
        angles: [0.0, 0.7853982, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 15.0, 5.0],
        angles: [0.0, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-3.535534, 15.0, 3.535534],
        angles: [0.0, -0.7853982, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-5.0, 15.0, 0.0],
        angles: [0.0, -1.5707964, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-3.535534, 15.0, -3.535534],
        angles: [0.0, -2.3561945, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-0.0, 15.0, -5.0],
        angles: [0.0, -3.1415927, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [3.535534, 15.0, -3.535534],
        angles: [0.0, -3.9269907, 0.0],
        cubes: &[Cuboid {
            u: 48.0,
            v: 0.0,
            origin: [-1.0, 0.0, -1.0],
            size: [2, 18, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
];

// ModelHorse.<init> (vanilla 1.8.9).
pub(super) const HORSE_HEAD: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-2.5, -10.0, -1.5],
        size: [5, 5, 7],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[
        Node {
            point: [0.0, 3.95, -10.0],
            angles: [0.5235988, 0.0, 0.0],
            cubes: &[Cuboid {
                u: 24.0,
                v: 18.0,
                origin: [-2.0, -10.0, -7.0],
                size: [4, 3, 6],
                inflate: 0.0,
                mirror: false,
            }],
            children: &[],
        },
        Node {
            point: [0.0, 4.0, -10.0],
            angles: [0.5235988, 0.0, 0.0],
            cubes: &[Cuboid {
                u: 24.0,
                v: 27.0,
                origin: [-2.0, -7.0, -6.5],
                size: [4, 2, 5],
                inflate: 0.0,
                mirror: false,
            }],
            children: &[],
        },
    ],
};
pub(super) const HORSE_FIELD_178711_B: Node = Node {
    point: [0.0, 3.95, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 24.0,
        v: 18.0,
        origin: [-2.0, -10.0, -7.0],
        size: [4, 3, 6],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FIELD_178712_C: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 24.0,
        v: 27.0,
        origin: [-2.0, -7.0, -6.5],
        size: [4, 2, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_LEFT_EAR: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [0.45, -12.0, 4.0],
        size: [2, 3, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_RIGHT_EAR: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 0.0,
        origin: [-2.45, -12.0, 4.0],
        size: [2, 3, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_MULE_LEFT_EAR: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.2617994],
    cubes: &[Cuboid {
        u: 0.0,
        v: 12.0,
        origin: [-2.0, -16.0, 4.0],
        size: [2, 7, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_MULE_RIGHT_EAR: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, -0.2617994],
    cubes: &[Cuboid {
        u: 0.0,
        v: 12.0,
        origin: [0.0, -16.0, 4.0],
        size: [2, 7, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_NECK: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 12.0,
        origin: [-2.05, -9.8, -2.0],
        size: [4, 14, 8],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_FACE_ROPES: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 80.0,
        v: 12.0,
        origin: [-2.5, -10.1, -7.0],
        size: [5, 5, 12],
        inflate: 0.20000005,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_MANE: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 58.0,
        v: 0.0,
        origin: [-1.0, -11.5, 5.0],
        size: [2, 16, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BODY: Node = Node {
    point: [0.0, 11.0, 9.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 34.0,
        origin: [-5.0, -8.0, -19.0],
        size: [10, 10, 24],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_TAIL_BASE: Node = Node {
    point: [0.0, 3.0, 14.0],
    angles: [-1.134464, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 0.0,
        origin: [-1.0, -1.0, 0.0],
        size: [2, 2, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_TAIL_MIDDLE: Node = Node {
    point: [0.0, 3.0, 14.0],
    angles: [-1.134464, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 38.0,
        v: 7.0,
        origin: [-1.5, -2.0, 3.0],
        size: [3, 4, 7],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_TAIL_TIP: Node = Node {
    point: [0.0, 3.0, 14.0],
    angles: [-1.40215, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 24.0,
        v: 3.0,
        origin: [-1.5, -4.5, 9.0],
        size: [3, 4, 7],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_LEFT_LEG: Node = Node {
    point: [4.0, 9.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 78.0,
        v: 29.0,
        origin: [-2.5, -2.0, -2.5],
        size: [4, 9, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_LEFT_SHIN: Node = Node {
    point: [4.0, 16.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 78.0,
        v: 43.0,
        origin: [-2.0, 0.0, -1.5],
        size: [3, 5, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_LEFT_HOOF: Node = Node {
    point: [4.0, 16.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 78.0,
        v: 51.0,
        origin: [-2.5, 5.1, -2.0],
        size: [4, 3, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_RIGHT_LEG: Node = Node {
    point: [-4.0, 9.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 96.0,
        v: 29.0,
        origin: [-1.5, -2.0, -2.5],
        size: [4, 9, 5],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_RIGHT_SHIN: Node = Node {
    point: [-4.0, 16.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 96.0,
        v: 43.0,
        origin: [-1.0, 0.0, -1.5],
        size: [3, 5, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_BACK_RIGHT_HOOF: Node = Node {
    point: [-4.0, 16.0, 11.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 96.0,
        v: 51.0,
        origin: [-1.5, 5.1, -2.0],
        size: [4, 3, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_LEFT_LEG: Node = Node {
    point: [4.0, 9.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 29.0,
        origin: [-1.9, -1.0, -2.1],
        size: [3, 8, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_LEFT_SHIN: Node = Node {
    point: [4.0, 16.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 41.0,
        origin: [-1.9, 0.0, -1.6],
        size: [3, 5, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_LEFT_HOOF: Node = Node {
    point: [4.0, 16.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 51.0,
        origin: [-2.4, 5.1, -2.1],
        size: [4, 3, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_RIGHT_LEG: Node = Node {
    point: [-4.0, 9.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 29.0,
        origin: [-1.1, -1.0, -2.1],
        size: [3, 8, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_RIGHT_SHIN: Node = Node {
    point: [-4.0, 16.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 41.0,
        origin: [-1.1, 0.0, -1.6],
        size: [3, 5, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_FRONT_RIGHT_HOOF: Node = Node {
    point: [-4.0, 16.0, -8.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 60.0,
        v: 51.0,
        origin: [-1.6, 5.1, -2.1],
        size: [4, 3, 4],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_MULE_LEFT_CHEST: Node = Node {
    point: [-7.5, 3.0, 10.0],
    angles: [0.0, 1.5707964, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 34.0,
        origin: [-3.0, 0.0, 0.0],
        size: [8, 8, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_MULE_RIGHT_CHEST: Node = Node {
    point: [4.5, 3.0, 10.0],
    angles: [0.0, 1.5707964, 0.0],
    cubes: &[Cuboid {
        u: 0.0,
        v: 47.0,
        origin: [-3.0, 0.0, 0.0],
        size: [8, 8, 3],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_SADDLE_BOTTOM: Node = Node {
    point: [0.0, 2.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 80.0,
        v: 0.0,
        origin: [-5.0, 0.0, -3.0],
        size: [10, 1, 8],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_SADDLE_FRONT: Node = Node {
    point: [0.0, 2.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 106.0,
        v: 9.0,
        origin: [-1.5, -1.0, -3.0],
        size: [3, 1, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_SADDLE_BACK: Node = Node {
    point: [0.0, 2.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 80.0,
        v: 9.0,
        origin: [-4.0, -1.0, 3.0],
        size: [8, 1, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_LEFT_SADDLE_ROPE: Node = Node {
    point: [5.0, 3.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 70.0,
        v: 0.0,
        origin: [-0.5, 0.0, -0.5],
        size: [1, 6, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_LEFT_SADDLE_METAL: Node = Node {
    point: [5.0, 3.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 74.0,
        v: 0.0,
        origin: [-0.5, 6.0, -1.0],
        size: [1, 2, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_RIGHT_SADDLE_ROPE: Node = Node {
    point: [-5.0, 3.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 80.0,
        v: 0.0,
        origin: [-0.5, 0.0, -0.5],
        size: [1, 6, 1],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_RIGHT_SADDLE_METAL: Node = Node {
    point: [-5.0, 3.0, 2.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 74.0,
        v: 4.0,
        origin: [-0.5, 6.0, -1.0],
        size: [1, 2, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_LEFT_FACE_METAL: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 74.0,
        v: 13.0,
        origin: [1.5, -8.0, -4.0],
        size: [1, 2, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_RIGHT_FACE_METAL: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.5235988, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 74.0,
        v: 13.0,
        origin: [-2.5, -8.0, -4.0],
        size: [1, 2, 2],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_LEFT_REIN: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 10.0,
        origin: [2.6, -6.0, -6.0],
        size: [0, 3, 16],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};
pub(super) const HORSE_HORSE_RIGHT_REIN: Node = Node {
    point: [0.0, 4.0, -10.0],
    angles: [0.0, 0.0, 0.0],
    cubes: &[Cuboid {
        u: 44.0,
        v: 5.0,
        origin: [-2.6, -6.0, -6.0],
        size: [0, 3, 16],
        inflate: 0.0,
        mirror: false,
    }],
    children: &[],
};

// ModelBoat.<init> (vanilla 1.8.9).
pub(super) const BOAT_BOAT_SIDES: &[Node] = &[
    Node {
        point: [0.0, 4.0, 0.0],
        angles: [1.5707964, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 8.0,
            origin: [-12.0, -8.0, -3.0],
            size: [24, 16, 4],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-11.0, 4.0, 0.0],
        angles: [0.0, 4.712389, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-10.0, -7.0, -1.0],
            size: [20, 6, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [11.0, 4.0, 0.0],
        angles: [0.0, 1.5707964, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-10.0, -7.0, -1.0],
            size: [20, 6, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 4.0, -9.0],
        angles: [0.0, 3.1415927, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-10.0, -7.0, -1.0],
            size: [20, 6, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 4.0, 9.0],
        angles: [0.0, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-10.0, -7.0, -1.0],
            size: [20, 6, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
];

// ModelMinecart.<init> (vanilla 1.8.9).
pub(super) const MINECART_SIDE_MODELS: &[Node] = &[
    Node {
        point: [0.0, 4.0, 0.0],
        angles: [1.5707964, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 10.0,
            origin: [-10.0, -8.0, -1.0],
            size: [20, 16, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [-9.0, 4.0, 0.0],
        angles: [0.0, 4.712389, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-8.0, -9.0, -1.0],
            size: [16, 8, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [9.0, 4.0, 0.0],
        angles: [0.0, 1.5707964, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-8.0, -9.0, -1.0],
            size: [16, 8, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 4.0, -7.0],
        angles: [0.0, 3.1415927, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-8.0, -9.0, -1.0],
            size: [16, 8, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 4.0, 7.0],
        angles: [0.0, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 0.0,
            v: 0.0,
            origin: [-8.0, -9.0, -1.0],
            size: [16, 8, 2],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
    Node {
        point: [0.0, 4.0, 0.0],
        angles: [-1.5707964, 0.0, 0.0],
        cubes: &[Cuboid {
            u: 44.0,
            v: 10.0,
            origin: [-9.0, -7.0, -1.0],
            size: [18, 14, 1],
            inflate: 0.0,
            mirror: false,
        }],
        children: &[],
    },
];
