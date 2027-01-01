use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const FROG: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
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
        one(TargetRule::CREATURE),
        &[Instruction::copy_tokens(Subject::Targets, 1)],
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

#[test]
fn replacing_an_embalmed_tokens_color_preserves_its_copiable_absent_mana_cost() {
    let _r = fixture_rules::activate(&[(Card::Shock, &FROG), (Card::Divination, &COPY)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let wrappings = put(&mut g, p, "Cursecloth Wrappings", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: wrappings,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let source = g.object_ref(bear);
    choose(
        &mut g,
        |a| matches!(a, Action::AnnounceEmbalm { source: object, .. } if *object == source),
    );
    while let Some(cost) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseActivationCost { .. }))
    {
        act(&mut g, cost);
    }
    pay(&mut g);
    settle(&mut g);
    let latest_token = |game: &Game| {
        (0..game.state.objects.len())
            .rfind(|&id| {
                let object = &game.state.objects[id];
                object.zone == Zone::Battlefield && object.is_token()
            })
            .unwrap() as CardId
    };
    let mut target = latest_token(&g);
    assert_eq!(g.object_view(target).colors, 1);
    assert!(g.object_view(target).has_subtype("Zombie"));
    for name in ["Shock", "Divination"] {
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        settle(&mut g);
        let fresh = latest_token(&g);
        assert_ne!(fresh, target);
        let v = g.object_view(fresh);
        assert_eq!(v.colors, 1 << ChoiceColor::Green.index());
        assert!(v.has_subtype("Frog") && !v.has_subtype("Zombie") && !v.has_subtype("Bear"));
        assert_eq!((v.power, v.toughness), (1, 1));
        assert_eq!(g.object_mana_value(fresh), 0);
        target = fresh;
    }
}
