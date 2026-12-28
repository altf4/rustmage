use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SHOW: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpellForOtherInstantsSorceriesThisTurn],
    }],
    ..CardRules::EMPTY
};
const RESPONSE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
const PLUMB: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::LoseLife(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastAfterRangedSacrifice,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(SpellCopyCount::RangedSacrifices)],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeRange { minimum: 0 },
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
    }],
    ..CardRules::EMPTY
};

fn reach_target_choice(game: &mut Game, owner: Player) {
    for _ in 0..16 {
        if game.observe(owner).retarget.is_some() {
            assert_eq!(game.actor(), Some(owner));
            return;
        }
        assert!(!game.state.stack.is_empty());
        act(game, Action::Pass);
    }
    panic!("copy target choice never appeared");
}

#[test]
fn self_cast_trigger_counts_its_controllers_responses_at_resolution_then_choices_are_independent() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHOW), (opt, &RESPONSE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let response = spawn(&mut game, p, opt, Zone::Hand);
    let other = spawn(&mut game, p.other(), opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(first)));
    assert_eq!(
        game.state.stack.len(),
        2,
        "a trigger exists even for the first qualifying cast"
    );
    let mut without_responses = game.clone();
    settle(&mut without_responses);
    assert_eq!(
        without_responses.counter_count(first, CounterKind::PlusOne),
        1
    );
    assert_eq!(
        without_responses.counter_count(second, CounterKind::PlusOne),
        0
    );
    cast(&mut game, response, None);
    act(&mut game, Action::Pass);
    cast(&mut game, other, None);
    reach_target_choice(&mut game, p);
    assert_eq!(game.observe(p).retarget.unwrap().remaining_copies, 0);
    let saved = game.snapshot();
    let action = Action::SetStackTarget {
        index: 0,
        target: Target::Card(second),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);
    assert_eq!(game.observe(p).players[p.index()].spells_cast_this_turn, 2);
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::FinishStackTargets);
    settle(&mut indexed);
    assert_eq!(indexed.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(indexed.counter_count(second, CounterKind::PlusOne), 0);
}

#[test]
fn an_opponents_copy_of_the_ability_counts_their_casts_without_subtracting_the_original() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHOW), (opt, &COPY_ABILITY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let target = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let response = spawn(&mut game, p.other(), opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let trigger = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Stack(trigger)));
    reach_target_choice(&mut game, p.other());
    assert_eq!(
        game.observe(p.other()).retarget.unwrap().remaining_copies,
        0
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 2);
    assert_eq!(
        game.observe(p).players[p.other().index()].spells_cast_this_turn,
        1
    );
}

#[test]
fn ranged_sacrifices_create_one_counterable_trigger_only_after_positive_completed_payment() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &PLUMB),
        (Card::HillGiant, &OBSERVER),
        (opt, &COUNTER_ABILITY),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let observer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let counter = spawn(&mut game, p.other(), opt, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let saved = game.snapshot();
    act(&mut game, Action::FinishAdditionalCostGroup);
    pay(&mut game);
    assert_eq!(
        game.state.stack.len(),
        2,
        "only the surviving battlefield observer saw this cast"
    );
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().id,
        observer
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[p.index()].life, 24);

    game.restore(&saved).unwrap();
    let illegal = game.object_ref(opposing);
    reject(&mut game, Action::ChooseAdditionalCost { object: illegal });
    for id in [observer, bear, dragon] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseAdditionalCost { object });
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    act(&mut game, Action::FinishAdditionalCostGroup);
    pay(&mut game);
    for id in [observer, bear, dragon] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.stack.len(), 2);
    let trigger = game.state.stack.last().unwrap();
    assert!(matches!(trigger.kind, StackKind::TriggeredAbility { .. }));
    assert_eq!(trigger.source.unwrap().id, spell);
    let trigger_id = trigger.id;
    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, counter, Some(Target::Stack(trigger_id)));
    settle(&mut countered);
    assert_eq!(countered.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(countered.state.players[p.index()].life, 19);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.iter().filter(|s| s.is_copy).count(), 3);
    assert_eq!(game.state.stack.len(), 4);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.state.players[p.index()].life, 16);
    assert_eq!(game.observe(p).players[p.index()].spells_cast_this_turn, 1);
}
