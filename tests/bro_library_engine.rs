use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::RecoverMilled {
                filter: MilledFilter::SubtypeOrKindsAtMost {
                    subtype: "Plains",
                    kinds: 1,
                    maximum: 3,
                },
                skip: 1,
            },
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
const SCRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ArrangeLibrary {
            player: PlayerSet::Controller,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::SourcePower,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn milled_recovery_uses_subtype_or_qualified_kind_and_exact_batch() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RECOVER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let stale = put(&mut game, p, "Plains", Zone::Graveyard);
    let land = put(&mut game, p, "Plains", Zone::Library);
    let small = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let large = put(&mut game, p, "Hill Giant", Zone::Library);
    let spell = put(&mut game, p, "Giant Growth", Zone::Library);
    let effect = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, effect, None);
    for _ in 0..2 {
        act(&mut game, Action::Pass)
    }
    let recover = |id| Action::RecoverMilled {
        object: Some(game.object_ref(id)),
    };
    let actions = game.legal_actions();
    for card in [small, land] {
        assert!(actions.contains(&recover(card)))
    }
    for card in [stale, large, spell] {
        assert!(!actions.contains(&recover(card)))
    }
    let take = recover(small);
    let mut decline = game.clone();
    act(&mut game, take);
    act(&mut decline, Action::RecoverMilled { object: None });
    assert_eq!(game.object_view(small).zone, Zone::Hand);
    assert_eq!(decline.object_view(small).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(decline.state.players[p.index()].life, 21);
}

#[test]
fn scaled_scry_reads_the_sources_last_power_and_remains_private() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SCRY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, source, None);
    for _ in 0..2 {
        act(&mut game, Action::Pass)
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    game.state.objects[source as usize].counters.plus_one = 1;
    game.move_object(source, Zone::Graveyard);
    for _ in 0..2 {
        act(&mut game, Action::Pass)
    }
    let choice = game.observe(p).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 3);
    assert!(!choice.surveil);
    assert!(game.observe(p.other()).library_choice.is_none());
}

#[test]
fn a_milled_card_can_acquire_the_eligible_type_in_the_graveyard() {
    const RECOVER_ARTIFACT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 1),
                Instruction::RecoverMilled {
                    filter: MilledFilter::Kinds(16),
                    skip: 0,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &RECOVER_ARTIFACT)]);
    for active in [false, true] {
        let p = Player::P1;
        let mut game = scenario(p);
        if active {
            put(&mut game, p, "Encroaching Mycosynth", Zone::Battlefield);
        }
        let bears = put(&mut game, p, "Grizzly Bears", Zone::Library);
        let spell = put(&mut game, p, "Shock", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let choice = Action::RecoverMilled {
            object: Some(game.object_ref(bears)),
        };
        if active {
            act(&mut game, choice);
            assert_eq!(game.object_view(bears).zone, Zone::Hand);
        } else {
            reject(&mut game, choice);
            assert_eq!(game.object_view(bears).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn recoverable_mill_follows_its_public_exile_destination_and_rejects_hidden_or_stale_cards() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RECOVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p.other(), "Rest in Peace", Zone::Battlefield);
    let bears = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(bears).zone, Zone::Exile);
    let object = game.object_ref(bears);
    let choice = Action::RecoverMilled {
        object: Some(object),
    };
    let mut hidden = game.clone();
    hidden.remember_face_down_exile(object, 0, None);
    reject(&mut hidden, choice.clone());
    let mut stale = game.clone();
    stale.move_object(bears, Zone::Hand);
    stale.move_object(bears, Zone::Exile);
    reject(&mut stale, choice.clone());
    act(&mut game, choice);
    assert_eq!(game.object_view(bears).zone, Zone::Hand);
}
