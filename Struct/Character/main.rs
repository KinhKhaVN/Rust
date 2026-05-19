use core::fmt;
use std::fmt::write;

struct  Character {
    kind_of: String,
    hp:   u16,
    mana: u16,
    attack_damage: u16,
    magic_damage:  u16
}

impl fmt::Display for Character {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> fmt::Result {
        write!(f, "{}\n", self.kind_of);
        write!(f, "{}\n", self.hp);
        write!(f, "{}\n", self.mana);
        write!(f, "{}\n", self.attack_damage);
        write!(f, "{}\n", self.magic_damage)
    }
}

fn main () {

    let mut witch = Character {
        kind_of: String::from("Witch"),
        hp: 600,
        mana: 400,
        attack_damage: 50,
        magic_damage: 0
    };

    let warrior = Character {
        kind_of: String::from("Warrior"),
        hp: witch.hp + 200,
        mana: witch.mana - 100,
        ..witch
    };

    println!("{}", &witch);
    println!("{}", &warrior);

}
