//! A conditional static grant must survive qualifying simultaneous departures.
use crate::support::*;
use rustmage as _;
use rustmage_core::ability_world::CharacteristicWorld;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CONDITIONAL_DEATH: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
            condition: StatValue::ControlledTransformedPermanents,
            ability: 0,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn sweep(game: &mut Game, spell: CardId) {
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn conditional_death_uses_the_frozen_granted_instance_before_the_entire_batch() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CONDITIONAL_DEATH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let transformed = put(&mut game, player, "Inverted Iceberg", Zone::Battlefield);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let sweeper = put(&mut game, player, "Day of Judgment", Zone::Hand);
    let observer_ref = game.object_ref(observer);
    let transformed_ref = game.object_ref(transformed);
    game.transform_permanent(transformed_ref);
    assert!(game.is_transformed(transformed));
    let view = game.object_view(observer);
    let grants = &view.abilities.as_ref().unwrap().grants;
    assert_eq!(grants.len(), 1);
    assert!(grants[0].conditional_self_death);

    let mut already_gone = game.clone();
    already_gone.move_object(transformed, Zone::Graveyard);
    sweep(&mut already_gone, sweeper);
    assert!(already_gone.state.stack.is_empty());

    let mut stolen = game.clone();
    stolen.change_controller(transformed_ref, player.other());
    sweep(&mut stolen, sweeper);
    assert!(stolen.state.stack.is_empty());

    let mut muted = game.clone();
    muted.remove_abilities_exact(
        &[observer_ref],
        observer_ref,
        player,
        AnimationDuration::EndOfTurn,
    );
    sweep(&mut muted, sweeper);
    assert!(muted.state.stack.is_empty());

    sweep(&mut game, sweeper);
    assert_eq!(game.object_view(transformed).zone, Zone::Graveyard);
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    let [trigger] = game.state.stack.as_slice() else {
        panic!("one pre-departure trigger");
    };
    assert_eq!(trigger.source.unwrap().object, observer_ref);
    assert_eq!(
        trigger.attachment_trigger.as_ref().unwrap().grantor,
        observer_ref
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn conditional_death_counts_a_modal_permanent_with_its_back_face_up() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CONDITIONAL_DEATH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let modal = put(&mut game, player, "Gwen Stacy", Zone::Hand);
    let sweeper = put(&mut game, player, "Day of Judgment", Zone::Hand);
    act(&mut game, Action::AnnounceBack { card: modal });
    pay(&mut game);
    settle(&mut game);
    assert!(game.is_transformed(modal));
    sweep(&mut game, sweeper);
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(modal).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn conditional_persist_keeps_its_predeparture_grant_and_uses_the_old_counter_count() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::HasColor {
                    filter: CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: false,
                    },
                    color: ChoiceColor::Red,
                },
                ability: 0,
            }],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::ReturnDeath(
                ReturnDeathFilter::SourceWithoutCounter(CounterKind::MinusOne),
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Day of Judgment", Zone::Hand);
    let mut absent = g.clone();
    sweep(&mut absent, spell);
    assert!(absent.state.stack.is_empty());
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let mut counted = g.clone();
    counted.add_counter(source, CounterKind::MinusOne, 1);
    sweep(&mut counted, spell);
    assert!(counted.state.stack.is_empty());
    sweep(&mut g, spell);
    assert_eq!(g.state.stack.len(), 1);
    let mut changed = g.clone();
    changed.move_object(source, Zone::Hand);
    changed.move_object(source, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(source));
    assert_eq!(g.counter_count(source, CounterKind::MinusOne), 1);
}

#[test]
fn owned_creature_deaths_follow_the_graveyard_instead_of_the_last_controller() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::OwnedCreature),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(own), p.other());
    g.change_controller(g.object_ref(opposing), p);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    g.move_object(land, Zone::Graveyard);
    g.move_object(opposing, Zone::Graveyard);
    assert!(g.state.pending_triggers.is_empty());
    g.move_object(own, Zone::Graveyard);
    assert_eq!(g.state.pending_triggers.len(), 1);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(opposing).zone, Zone::Graveyard);
    assert!(g.on_battlefield(own));
    assert_eq!(g.object_view(own).controller, p);
}
