//! Optional untargeted loyalty placement with the existing live battlefield filter.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SCROUNGER: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Expression {
                value: StatValue::CreaturesDiedThisTurn,
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::Loyalty,
                filter: BattlefieldFilter {
                    kinds: 64,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Liliana"),
                    max_mana: u32::MAX,
                },
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: Some(0),
        }],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select(game: &Game, planeswalker: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(planeswalker),
    }
}

#[test]
fn end_step_loyalty_choice_uses_current_control_and_planeswalker_subtype() {
    let carrier = Card::from_name("Malakir Blood-Priest").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &SCROUNGER)]);
    let player = Player::P0;
    let opponent = player.other();
    for active in [player, opponent] {
        let mut game = scenario(active);
        game.state.step = Step::Main2;
        put(&mut game, player, "Malakir Blood-Priest", Zone::Battlefield);
        let own = put(&mut game, player, "Liliana of the Veil", Zone::Battlefield);
        let wrong_subtype = put(
            &mut game,
            player,
            "Elspeth, Storm Slayer",
            Zone::Battlefield,
        );
        let foreign = put(
            &mut game,
            opponent,
            "Liliana of the Veil",
            Zone::Battlefield,
        );
        for walker in [own, wrong_subtype, foreign] {
            game.add_counter(walker, CounterKind::Loyalty, 4);
        }
        let victim = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let mut no_death = game.clone();
        pass_pair(&mut no_death);
        assert!(no_death.observe(player).stack.is_empty());
        assert!(no_death.observe(player).effect_choice.is_none());

        game.move_object(victim, Zone::Graveyard);
        pass_pair(&mut game);
        let view = game.observe(player);
        assert_eq!(view.stack.len(), 1);
        assert!(view.stack[0].targets.is_empty());
        let mut changed = game.clone();
        changed.phase_out_batch(&[own]);
        changed.change_controller(changed.object_ref(foreign), player);
        pass_pair(&mut changed);
        let invalid = select(&changed, own);
        reject(&mut changed, invalid);
        let newly_controlled = select(&changed, foreign);
        act(&mut changed, newly_controlled);
        settle(&mut changed);
        assert_eq!(changed.object_view(foreign).counters.loyalty, 5);

        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        for invalid in [wrong_subtype, foreign] {
            let invalid = select(&game, invalid);
            reject(&mut game, invalid);
        }
        let start = game.snapshot();
        let choice = select(&game, own);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(own).counters.loyalty, 5);
        assert_eq!(game.object_view(wrong_subtype).counters.loyalty, 4);
        assert_eq!(game.object_view(foreign).counters.loyalty, 4);

        indexed.restore(&start).unwrap();
        act(&mut indexed, Action::ChooseOptional { accept: false });
        settle(&mut indexed);
        assert_eq!(indexed.object_view(own).counters.loyalty, 4);
    }
}
