use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1 | 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 3,
        }),
        &[Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(
            Keywords::HASTE,
        )],
    ),
    ..CardRules::EMPTY
};

fn until(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("the expected combat or turn step did not arrive");
}

#[test]
fn every_successful_entrant_gets_haste_through_cleanup_without_a_type_change_or_sacrifice() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Mox Jasper", Zone::Graveyard);
    let ordinary = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let throne = put(&mut game, p.other(), "Roaming Throne", Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let ids = [artifact, ordinary, throne];
    let original = ids.map(|id| game.object_ref(id));
    announce(&mut game, spell, &ids.map(Target::Card));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let choose_type = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
    };
    assert_eq!(game.actor(), Some(p));
    assert!(game.legal_actions().contains(&choose_type));
    assert!(
        ids.iter()
            .all(|&id| game.object_view(id).zone == Zone::Graveyard)
    );
    let before = game.snapshot();
    let mut indexed = game.clone();
    let at = game
        .legal_actions()
        .iter()
        .position(|a| *a == choose_type)
        .unwrap();
    act(&mut game, choose_type.clone());
    indexed.apply_index(p, indexed.revision(), at).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert!(indexed.legal_actions().contains(&choose_type));
    settle(&mut game);
    for (id, old) in ids.into_iter().zip(original) {
        let entrant = game.object_view(id);
        assert_ne!(entrant.reference, old);
        assert_eq!((entrant.zone, entrant.controller), (Zone::Battlefield, p));
        assert!(entrant.keywords.contains(Keywords::HASTE));
    }
    assert_eq!(game.object_view(throne).owner, p.other());
    assert!(game.object_view(throne).has_subtype("Bear"));
    assert_eq!(game.object_view(artifact).kinds, 16);
    let attack = Action::Attack { card: ordinary };
    until(&mut game, |g| g.legal_actions().contains(&attack));
    reject(&mut game, Action::Attack { card: artifact });
    act(&mut game, attack);
    act(&mut game, Action::Attack { card: throne });
    act(&mut game, Action::FinishAttackers);
    until(&mut game, |g| {
        g.state.step == Step::End
            && g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
    });
    for id in ids {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert!(game.object_view(id).keywords.contains(Keywords::HASTE));
    }
    until(&mut game, |g| {
        g.state.active == p.other() && g.state.step == Step::Main1
    });
    for id in ids {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert!(!game.object_view(id).keywords.contains(Keywords::HASTE));
    }
}

#[test]
fn a_missing_or_prevented_graveyard_target_receives_no_keyword_and_other_targets_resolve() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let next = put(&mut game, p, "Goblin Piker", Zone::Graveyard);
    let hearse = put(&mut game, p.other(), "Unlicensed Hearse", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let targets = [Target::Card(first), Target::Card(next)];
    let mut blocked = game.clone();
    put(
        &mut blocked,
        p.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    announce(&mut blocked, spell, &targets);
    settle(&mut blocked);
    for id in [first, next] {
        let object = blocked.object_view(id);
        assert_eq!(object.zone, Zone::Graveyard);
        assert!(!object.keywords.contains(Keywords::HASTE));
    }
    announce(&mut game, spell, &targets);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: hearse,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);
    let absent = game.object_view(first);
    assert_eq!(absent.zone, Zone::Exile);
    assert!(!absent.keywords.contains(Keywords::HASTE));
    let returned = game.object_view(next);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert!(returned.keywords.contains(Keywords::HASTE));
}
