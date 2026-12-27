//! The losing opponent is determined by live legendary card types and control.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const BOLAS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(-8),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(
            PlayerSet::OpponentsWithoutControlledPermanents(&[
                ControlledPermanentFilter {
                    all_kinds: 1,
                    legendary: true,
                    ..ControlledPermanentFilter::ANY
                },
                ControlledPermanentFilter {
                    all_kinds: PLANESWALKER_KIND,
                    legendary: true,
                    ..ControlledPermanentFilter::ANY
                },
            ]),
        )],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn last_loyalty_ultimate_checks_the_opponents_live_legendary_creatures_or_walkers() {
    let source = Card::from_name("Vivien, Arkbow Ranger").unwrap();
    let _rules = fixture_rules::activate(&[(source, &BOLAS)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, opponent, source, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 8);
        game.record_control(game.object_ref(source), player, None);
        let creature = put(&mut game, opponent, "Lyra Dawnbringer", Zone::Battlefield);
        game.record_control(game.object_ref(creature), player, None);
        let walker = put(
            &mut game,
            player,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 4);
        let artifact = put(&mut game, opponent, "The Celestus", Zone::Battlefield);
        assert!(game.object_view(artifact).is_legendary());
        let copy = put(&mut game, opponent, "Mazemind Tome", Zone::Battlefield);
        let mut recipe = game.copiable_recipe(game.object_ref(walker));
        recipe.overrides = Some(CopyOverrides {
            legendary: Some(false),
            ..CopyOverrides::NONE
        });
        game.apply_temporary_copy(game.object_ref(copy), recipe, CopyDeadline::EndOfTurn);
        game.add_counter(copy, CounterKind::Loyalty, 4);
        assert_eq!(
            game.current_kinds(copy) & PLANESWALKER_KIND,
            PLANESWALKER_KIND
        );
        assert!(!game.object_view(copy).is_legendary());

        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.state.stack.len(), 1);

        for control in [creature, walker] {
            let mut survives = game.clone();
            survives.record_control(survives.object_ref(control), opponent, None);
            assert!(survives.object_view(control).is_legendary());
            settle(&mut survives);
            assert_eq!(survives.outcome(), None);
        }

        settle(&mut game);
        assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
    }
}
