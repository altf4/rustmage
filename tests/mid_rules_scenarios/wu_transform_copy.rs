use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        as_transform: Some(AsTransformEffect::CopyLinkedCreatureWithFaceName {
            exceptions: CopyExceptions {
                base: Some((4, 4)),
                add_colors: 2 | 4,
                add_zombie_subtype: true,
                ..CopyExceptions::NONE
            },
            legendary: true,
            counter: CounterKind::PlusOne,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CHANGE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::TransformTarget]),
    ..CardRules::EMPTY
};

#[test]
fn an_external_transform_copies_one_exact_link_and_counts_all_live_creature_links() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules =
        fixture_rules::activate(&[(front, &FRONT), (back, &BACK), (Card::Divination, &CHANGE)]);
    rules.pair_faces(front, back);
    let mut g = scenario(who);
    let body = spawn(&mut g, who, front, Zone::Battlefield);
    let source = g.object_ref(body);
    let hound = put(&mut g, who, "Goldhound", Zone::Exile);
    let hawk = put(&mut g, who, "Healer's Hawk", Zone::Exile);
    let ordinary = put(&mut g, who, "Opt", Zone::Exile);
    let stale = put(&mut g, who, "Goldhound", Zone::Exile);
    for id in [hound, hawk, ordinary, stale] {
        g.link_exile_to_ability(source, None, g.object_ref(id));
    }
    g.move_object(stale, Zone::Graveyard);
    g.move_object(stale, Zone::Exile);
    let wrong_origin = put(&mut g, who, "Goldhound", Zone::Exile);
    g.link_exile_to_ability(source, Some(101), g.object_ref(wrong_origin));
    let wrong_cohort = put(&mut g, who, "Goldhound", Zone::Exile);
    g.link_exile_with_cohort(source, None, Some(101), g.object_ref(wrong_cohort));
    let doubler = put(&mut g, who, "Doubling Season", Zone::Battlefield);
    let ozolith = put(
        &mut g,
        who,
        "Ozolith, the Shattered Spire",
        Zone::Battlefield,
    );
    let spell = spawn(&mut g, who, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [ordinary, stale, wrong_origin, wrong_cohort] {
        let a = Action::ChooseTransformCopy {
            object: g.object_ref(id),
        };
        reject(&mut g, a);
    }
    let a = Action::ChooseTransformCopy {
        object: g.object_ref(hound),
    };
    let snap = g.snapshot();
    let mut fork = g.clone();
    let i = g.legal_actions().iter().position(|x| x == &a).unwrap();
    fork.apply_index(who, fork.revision(), i).unwrap();
    act(&mut g, a);
    assert_eq!(g.snapshot(), fork.snapshot());
    assert_eq!(g.state.pending, Pending::Replacement { player: who });
    let choose = Action::ChooseReplacement {
        source: g.object_ref(ozolith),
        ability: 0,
    };
    act(&mut g, choose);
    settle(&mut g);
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 6);
    assert_eq!(stats(&g, body), (10, 10));
    let v = g.object_view(body);
    assert_eq!(v.name(), back.name());
    assert!(v.is_legendary());
    assert_eq!(v.colors, 2 | 4 | 8);
    assert_eq!(v.kinds & (16 | 1), 17);
    assert!(g.has_subtype(body, "Zombie") && g.has_subtype(body, "Dog"));
    assert!(
        g.keywords(body)
            .contains(Keywords::MENACE.union(Keywords::FIRST_STRIKE))
    );
    assert!(
        g.state.objects[body as usize]
            .card
            .activation(0)
            .mana_production()
            .is_some()
    );
    assert_eq!(g.object_view(hound).zone, Zone::Exile);
    let recipe = g.copiable_recipe(source);
    g.move_object(body, Zone::Hand);
    assert_eq!(g.object_view(body).card, front);
    let group = [TokenGroupView {
        token: recipe.definition,
        amount: 1,
        tapped: false,
    }];
    let duplicate = g.create_copy_groups_inner(who, &group, &[Some(recipe)], None)[0].card;
    assert!(!g.advance_entries());
    assert_eq!(stats(&g, duplicate), (4, 4));
    assert_eq!(g.object_view(duplicate).name(), back.name());
    assert_eq!(g.object_view(duplicate).colors, 2 | 4 | 8);
    assert!(g.has_subtype(duplicate, "Dog") && g.has_subtype(duplicate, "Zombie"));
    assert!(g.object_view(duplicate).is_legendary());
    fork.restore(&snap).unwrap();
    let a = Action::ChooseTransformCopy {
        object: fork.object_ref(hawk),
    };
    act(&mut fork, a);
    let a = Action::ChooseReplacement {
        source: fork.object_ref(doubler),
        ability: 1,
    };
    act(&mut fork, a);
    settle(&mut fork);
    assert_eq!(fork.counter_count(body, CounterKind::PlusOne), 5);
    assert_eq!(fork.object_view(body).colors, 1 | 2 | 4);
    assert!(fork.keywords(body).contains(Keywords::LIFELINK));
}

#[test]
fn a_new_incarnation_transforming_without_links_keeps_its_own_face() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules =
        fixture_rules::activate(&[(front, &FRONT), (back, &BACK), (Card::Divination, &CHANGE)]);
    rules.pair_faces(front, back);
    let mut g = scenario(who);
    let body = spawn(&mut g, who, front, Zone::Battlefield);
    let old = g.object_ref(body);
    let card = put(&mut g, who, "Goldhound", Zone::Exile);
    g.link_exile_to_ability(old, None, g.object_ref(card));
    g.move_object(body, Zone::Hand);
    g.move_object(body, Zone::Battlefield);
    let spell = spawn(&mut g, who, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).card, back);
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 0);
    assert!(g.copy_recipe(g.object_ref(body)).is_none());
}

#[test]
fn a_copied_as_transform_ability_uses_links_for_its_own_acquisition() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules =
        fixture_rules::activate(&[(front, &FRONT), (back, &BACK), (Card::Divination, &CHANGE)]);
    rules.pair_faces(front, back);
    let mut g = scenario(who);
    let body = spawn(&mut g, who, front, Zone::Battlefield);
    let source = g.object_ref(body);
    let native = put(&mut g, who, "Goldhound", Zone::Exile);
    g.link_exile_to_ability(source, None, g.object_ref(native));
    g.apply_temporary_copy(source, CopyRecipe::new(back), CopyDeadline::EndOfTurn);
    let acquired = g.copy_ability_origin(source);
    assert!(acquired.is_some());
    let acquired_card = put(&mut g, who, "Healer's Hawk", Zone::Exile);
    g.link_exile_to_ability(source, acquired, g.object_ref(acquired_card));
    let spell = spawn(&mut g, who, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let wrong = Action::ChooseTransformCopy {
        object: g.object_ref(native),
    };
    reject(&mut g, wrong);
    let right = Action::ChooseTransformCopy {
        object: g.object_ref(acquired_card),
    };
    act(&mut g, right);
    settle(&mut g);
    assert_eq!(stats(&g, body), (5, 5));
    assert!(g.keywords(body).contains(Keywords::LIFELINK));
    assert!(g.has_subtype(body, "Bird") && g.has_subtype(body, "Zombie"));
}

#[test]
fn the_transformed_copy_survives_phasing_and_ends_on_a_zone_change() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules =
        fixture_rules::activate(&[(front, &FRONT), (back, &BACK), (Card::Divination, &CHANGE)]);
    rules.pair_faces(front, back);
    let mut g = scenario(who);
    let body = spawn(&mut g, who, front, Zone::Battlefield);
    let original = g.object_ref(body);
    let hawk = put(&mut g, who, "Healer's Hawk", Zone::Exile);
    g.link_exile_to_ability(original, None, g.object_ref(hawk));
    let spell = spawn(&mut g, who, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let copy = Action::ChooseTransformCopy {
        object: g.object_ref(hawk),
    };
    act(&mut g, copy);
    settle(&mut g);
    let slip = put(&mut g, who, "Slip Out the Back", Zone::Hand);
    cast(&mut g, slip, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::PhasedOut);
    g.begin_turn_after(None);
    assert_eq!(g.object_ref(body), original);
    let v = g.object_view(body);
    assert_eq!(
        (v.zone, v.name(), v.colors),
        (Zone::Battlefield, back.name(), 1 | 2 | 4)
    );
    assert!(g.has_subtype(body, "Bird") && g.has_subtype(body, "Zombie"));
    assert!(
        g.keywords(body)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, body), (6, 6));

    let bounce = put(&mut g, who, "Unsummon", Zone::Hand);
    g.state.players[who.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, bounce, Some(Target::Card(body)));
    settle(&mut g);
    let returned = g.object_view(body);
    assert_eq!((returned.zone, returned.card), (Zone::Hand, front));
    assert_ne!(returned.reference, original);
    assert!(g.temporary_copy_view(returned.reference).is_none());
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 0);
}
