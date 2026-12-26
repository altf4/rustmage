//! Freeze the planeswalker cohort and keep independent Dragon damage sources.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const ATTACK_REACTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureAttacksYouOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::ControlledSubtypeDealsDamageToEventObject {
            subtype: "Dragon",
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReplaceControlledPermanentForms {
            kinds: PLANESWALKER_KIND,
            color: ChoiceColor::Red,
            spec: AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                base: Some((4, 4)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            },
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player, name: &str) -> CardId {
    let id = put(game, player, name, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, 4);
    id
}

fn begin_attack(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn dragon_damage_uses_each_live_source_and_the_exact_attacker() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &ATTACK_REACTION)]);
    for attacker in [Player::P0, Player::P1] {
        let defender = attacker.other();
        let mut game = scenario(attacker);
        spawn(&mut game, defender, provider, Zone::Battlefield);
        let walker = walker(&mut game, defender, "Vivien, Arkbow Ranger");
        let red = put(&mut game, defender, "Shivan Dragon", Zone::Battlefield);
        let blue = put(
            &mut game,
            defender,
            "Iymrith, Desert Doom",
            Zone::Battlefield,
        );
        put(&mut game, attacker, "Rapacious Dragon", Zone::Battlefield);
        let target = put(&mut game, attacker, "Colossal Dreadmaw", Zone::Battlefield);
        let red_source = game.object_ref(red);
        let blue_source = game.object_ref(blue);
        let attacked = game.object_ref(target);
        game.grant_keyword_effects(&[red], red_source, Keywords::DEATHTOUCH);
        game.grant_keyword_effects(&[blue], blue_source, Keywords::LIFELINK);
        begin_attack(&mut game);
        let walker = game.object_ref(walker);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: target,
                defender: walker,
            },
        );
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.stack.last().unwrap().targets.is_empty());

        let mut shielded = game.clone();
        shielded.grant_keyword_effects(
            &[target],
            attacked,
            Keywords::protection_from_color(ChoiceColor::Red),
        );
        settle(&mut shielded);
        assert_eq!(shielded.object_view(target).zone, Zone::Battlefield);
        assert_eq!(shielded.object_view(target).damage, 1);
        assert_eq!(shielded.state.players[defender.index()].life, 21);
        let history = shielded.observe(defender).creature_damage_history;
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].source, blue_source);
        assert_eq!(history[0].recipient, attacked);

        let mut departed = game.clone();
        departed.move_object(target, Zone::Graveyard);
        departed.move_object(target, Zone::Battlefield);
        settle(&mut departed);
        assert_ne!(departed.object_ref(target), attacked);
        assert_eq!(departed.object_view(target).damage, 0);
        assert_eq!(departed.state.players[defender.index()].life, 20);

        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        assert_eq!(game.state.players[defender.index()].life, 21);
        let history = game.observe(defender).creature_damage_history;
        assert_eq!(history.len(), 2);
        for source in [red_source, blue_source] {
            assert!(
                history
                    .iter()
                    .any(|hit| hit.source == source && hit.recipient == attacked)
            );
        }
    }
}

#[test]
fn animating_the_controlled_walker_cohort_preserves_loyalty_and_copiable_values() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &ANIMATE)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let first = walker(&mut game, player, "Vivien, Arkbow Ranger");
    let second = walker(&mut game, player, "Ajani, Caller of the Pride");
    let opposing = walker(&mut game, other, "Vivien, Arkbow Ranger");
    let before = [first, second].map(|id| game.copiable_recipe(game.object_ref(id)));
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = walker(&mut game, player, "Chandra, Novice Pyromancer");
    assert_eq!(game.current_kinds(late), PLANESWALKER_KIND);
    assert_eq!(game.current_kinds(opposing), PLANESWALKER_KIND);
    for (index, id) in [first, second].into_iter().enumerate() {
        let view = game.object_view(id);
        assert_eq!(view.kinds, 1);
        assert!(view.has_subtype("Dragon"));
        assert!(view.keywords.contains(Keywords::FLYING));
        assert_eq!(view.colors, 1 << ChoiceColor::Red.index());
        assert_eq!(stats(&game, id), (4, 4));
        assert_eq!(game.counter_count(id, CounterKind::Loyalty), 4);
        assert_eq!(game.copiable_recipe(game.object_ref(id)), before[index]);
        assert!(ability_world::CharacteristicWorld::legendary(&game, id));
    }
    assert!(!game.object_view(first).has_subtype("Vivien"));
    assert!(game.legal_actions().iter().any(|action| {
        matches!(
            action,
            Action::Activate { card, ability: 0, .. }
            | Action::AnnounceActivate { card, ability: 0, .. }
            | Action::BeginActivate { card, ability: 0, .. }
            if *card == second
        )
    }));
    game.finish_cleanup();
    assert_eq!(game.current_kinds(first), PLANESWALKER_KIND);
    assert_eq!(game.current_kinds(second), PLANESWALKER_KIND);
    assert!(!game.keywords(second).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(second, CounterKind::Loyalty), 4);
}
