use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const FROG: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutSubtype("Frog"),
        }),
        &[Instruction::CreateCreatureFormCopyToken {
            subtype: "Frog",
            colors: 1 << ChoiceColor::Green.index(),
            base: (1, 1),
        }],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn frog_copy_replaces_creature_subtypes_retains_equipment_and_is_copiable() {
    let _r = fixture_rules::activate(&[(Card::Shock, &FROG), (Card::Divination, &COPY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let boar = put(&mut g, p.other(), "Bronzeplate Boar", Zone::Battlefield);
    let frog = put(&mut g, p.other(), "Poison Dart Frog", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(frog),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(boar),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let token = g
        .state
        .objects
        .iter()
        .enumerate()
        .find(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
        .unwrap()
        .0 as CardId;
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(token)));
    settle(&mut g);
    let mut n = 0;
    for (id, o) in g
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
    {
        let v = g.object_view(id as CardId);
        assert_eq!(o.controller, p);
        assert!(v.has_subtype("Frog") && v.has_subtype("Equipment") && !v.has_subtype("Boar"));
        assert_eq!(v.kinds & 17, 17);
        assert_eq!(v.colors, 1 << ChoiceColor::Green.index());
        assert_eq!((v.power, v.toughness), (1, 1));
        assert!(v.keywords.contains(Keywords::TRAMPLE));
        n += 1;
    }
    assert_eq!(n, 2);
}
