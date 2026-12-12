use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLOOD: Card = Card::from_catalogue_id(5346);
const COUNT: StatValue = StatValue::Tokens(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Blood"),
    basic: false,
    other: false,
    cards_only: false,
});
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YouCreateTokenWithSubtype("Blood"),
            guard: StepGuard::Expression {
                value: COUNT,
                minimum: Some(5),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const BLOOD_TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Token,
    },
    predicate: &TargetPredicate::Subtype("Blood"),
};
const BAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(BLOOD_TARGET)),
        &[
            Instruction::AnimateTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Bat"]),
                base: Some((2, 2)),
                keywords: Keywords::FLYING.union(Keywords::HASTE),
                duration: AnimationDuration::Permanent,
            }),
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(4),
                duration: AnimationDuration::Permanent,
            },
        ],
    ),
    ..CardRules::EMPTY
};
fn order(game: &mut Game) {
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
}
#[test]
fn created_token_occurrences_see_the_whole_batch_recheck_the_threshold_and_exclude_other_entries() {
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let p = Player::P0;
    let mut root = scenario(p);
    spawn(&mut root, p, observer, Zone::Battlefield);
    spawn(&mut root, p.other(), observer, Zone::Battlefield);
    let creature = spawn(&mut root, p, Card::GrizzlyBears, Zone::Hand);
    root.move_object(creature, Zone::Battlefield);
    order(&mut root);
    assert!(root.state.stack.is_empty());
    let prior = [0; 3].map(|_| spawn(&mut root, p, BLOOD, Zone::Battlefield));
    root.create_tokens(p, BLOOD, 1, false);
    root.advance_replacements(false);
    order(&mut root);
    assert!(root.state.stack.is_empty());
    let mut returned = root.clone();
    // CR 111.12. Drafna copies a permanent spell, and that copy can enter
    // as a Blood token without its controller creating a Blood token.
    let drafna = put(
        &mut returned,
        p,
        "Drafna, Founder of Lat-Nam",
        Zone::Battlefield,
    );
    let metamorph = put(&mut returned, p, "Hulking Metamorph", Zone::Hand);
    cast(&mut returned, metamorph, None);
    act(
        &mut returned,
        Action::AnnounceActivate {
            card: drafna,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut returned,
        Action::ChooseTarget {
            target: Target::Spell(metamorph),
        },
    );
    if returned.legal_actions().contains(&Action::FinishTargets) {
        act(&mut returned, Action::FinishTargets);
    }
    pay(&mut returned);
    act(&mut returned, Action::Pass);
    act(&mut returned, Action::Pass);
    let copy = returned.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy = copy.source.unwrap().id;
    act(&mut returned, Action::Pass);
    act(&mut returned, Action::Pass);
    let blood = returned.object_ref(prior[0]);
    act(
        &mut returned,
        Action::ChooseEntryCopy {
            object: Some(blood),
        },
    );
    assert!(returned.object_view(copy).is_token());
    assert!(returned.has_subtype(copy, "Blood"));
    assert_eq!(returned.object_view(copy).zone, Zone::Battlefield);
    assert_eq!(returned.state.stack.len(), 1);
    assert_eq!(returned.state.stack[0].source.unwrap().id, metamorph);
    act(&mut returned, Action::Pass);
    act(&mut returned, Action::Pass);
    act(&mut returned, Action::ChooseEntryCopy { object: None });
    settle(&mut returned);
    assert_eq!(returned.state.players[p.index()].life, 20);

    put(&mut root, p, "Doubling Season", Zone::Battlefield);
    root.create_tokens(p, BLOOD, 1, false);
    root.advance_replacements(false);
    order(&mut root);
    assert_eq!(root.state.stack.len(), 2);
    let mut shrunk = root.clone();
    for id in prior {
        shrunk.move_object(id, Zone::Exile);
    }
    settle(&mut shrunk);
    assert_eq!(shrunk.state.players[p.index()].life, 20);
    settle(&mut root);
    assert_eq!(root.state.players[p.index()].life, 22);
    assert_eq!(root.state.players[p.other().index()].life, 20);

    root.stage_copy_creation(p, CopyRecipe::new(BLOOD), 1);
    root.advance_replacements(false);
    order(&mut root);
    assert_eq!(root.state.stack.len(), 2);
    settle(&mut root);
    assert_eq!(root.state.players[p.index()].life, 24);
}

#[test]
fn an_animated_blood_remains_a_black_bat_artifact_token_with_its_printed_activation_after_cleanup()
{
    let _rules = fixture_rules::activate(&[(Card::Divination, &BAT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let blood = spawn(&mut game, p, BLOOD, Zone::Battlefield);
    let opposed = spawn(&mut game, p.other(), BLOOD, Zone::Battlefield);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposed),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blood),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    game.finish_cleanup();
    let object = game.object_view(blood);
    assert_eq!(object.kinds & (1 | 16), 1 | 16);
    assert!(object.has_subtype("Bat") && object.has_subtype("Blood") && object.is_token());
    assert_eq!((object.power, object.toughness, object.colors), (2, 2, 4));
    assert!(
        object
            .keywords
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    let discard = put(&mut game, p, "Forest", Zone::Hand);
    let object = game.object_ref(discard);
    let library = game.state.players[p.index()].library.len();
    game.state.players[p.index()].mana[0] = 1;
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: blood,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    settle(&mut game);
    assert_ne!(game.state.objects[blood as usize].zone, Zone::Battlefield);
    assert_eq!(game.state.objects[discard as usize].zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].library.len(), library - 1);
}
