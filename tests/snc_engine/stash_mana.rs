use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const STASH_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::Stash,
                    amount: 1,
                },
            ],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: 31,
                amount: &StatValue::SourceCounters(CounterKind::Stash),
            })],
        },
    ],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn sacrifice_uses_the_departed_stash_count_in_the_owned_output_and_parent_funding() {
    let definition = Card::from_name("Hedron Archive").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &STASH_SOURCE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Battlefield);
        let spell = put(&mut game, player, "Quick Study", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        let mut empty = game.clone();
        act(&mut empty, activate(source, 1, [0; 6]));
        assert_eq!(empty.object_view(source).zone, Zone::Graveyard);
        assert_eq!(empty.state.players[player.index()].mana, [0; 6]);
        assert_eq!(empty.state.pending, Pending::Priority);

        act(&mut game, activate(source, 0, [0, 0, 0, 1, 0, 0]));
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 1, 0, 0]);
        assert_eq!(game.counter_count(source, CounterKind::Stash), 1);
        reject(&mut game, activate(source, 1, [0; 6]));
        game.untap_objects(&[source], untap_rules::UntapCause::Effect);
        game.add_counter(source, CounterKind::Stash, 2);
        game.add_counter(source, CounterKind::Charge, 4);
        game.state.players[player.index()].mana = [0; 6];

        let blue = [0, 3, 0, 0, 0, 0];
        let mut standalone = game.clone();
        act(&mut standalone, activate(source, 1, [0; 6]));
        assert_eq!(standalone.object_view(source).zone, Zone::Graveyard);
        assert_eq!(standalone.counter_count(source, CounterKind::Stash), 0);
        let all_colors = standalone.legal_actions();
        assert_eq!(
            all_colors
                .iter()
                .filter(|action| matches!(action, Action::ChooseMana { .. }))
                .count(),
            5
        );
        for color in 0..5 {
            let mut production = [0; 6];
            production[color] = 3;
            assert!(all_colors.contains(&Action::ChooseMana { production }));
        }
        reject(
            &mut standalone,
            Action::ChooseMana {
                production: [0, 0, 0, 0, 0, 3],
            },
        );
        reject(
            &mut standalone,
            Action::ChooseMana {
                production: [1, 2, 0, 0, 0, 0],
            },
        );
        let choose_blue = Action::ChooseMana { production: blue };
        let index = all_colors.iter().position(|a| *a == choose_blue).unwrap();
        let saved = standalone.snapshot();
        let mut indexed = standalone.clone();
        indexed
            .apply_index(player, standalone.revision(), index)
            .unwrap();
        act(&mut standalone, choose_blue.clone());
        assert_eq!(standalone.snapshot(), indexed.snapshot());
        assert_eq!(standalone.state.players[player.index()].mana, blue);
        standalone.restore(&saved).unwrap();
        assert!(standalone.legal_actions().contains(&choose_blue));

        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, activate(source, 1, blue));
        pay(&mut game);
        assert_eq!(game.state.stack.last().unwrap().cast.unwrap().payment, blue);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    }
}
