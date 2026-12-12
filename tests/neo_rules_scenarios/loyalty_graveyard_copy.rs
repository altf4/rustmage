//! An exact graveyard mana value constrains a variable loyalty payment.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const fn own_nonland_graveyard(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds,
        relation: 0,
        other: false,
        nonland: true,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::Union(&[
                own_nonland_graveyard(1 | 16 | 32 | 64),
                TargetRule::Filtered {
                    base: &own_nonland_graveyard(0),
                    predicate: &TargetPredicate::Kinds(256),
                },
            ]),
            amount: AmountValue::ChosenX,
            value: None,
        }),
        program: &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Loyalty,
            },
            Instruction::ExileAndCopyGraveyardCard,
        ],
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};

fn copies(game: &Game, name: &str) -> Vec<CardId> {
    (0..game.state.objects.len() as CardId)
        .filter(|&id| {
            let view = game.object_view(id);
            view.zone == Zone::Battlefield && view.is_token() && view.name() == name
        })
        .collect()
}

#[test]
fn exact_loyalty_only_offers_payable_target_values_and_copies_the_printed_permanent() {
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _fixture = fixture_rules::activate(&[(walker, &RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 5);
        let begin = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let enemy = put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Graveyard,
        );
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let instant = put(&mut game, player, "Shock", Zone::Graveyard);
        let expensive = put(&mut game, player, "Shivan Dragon", Zone::Graveyard);
        reject(&mut game, begin.clone());
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
        put(&mut game, player, "Hill Giant", Zone::Graveyard);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let mut zero = game.clone();
        put(&mut zero, player, "Mox Jasper", Zone::Graveyard);
        act(&mut zero, begin.clone());
        assert!(zero.source_counter_choice().unwrap().contains(0));
        let mut battle = game.clone();
        let siege = put(
            &mut battle,
            player,
            "Invasion of Zendikar // Awakened Skyclave",
            Zone::Graveyard,
        );
        act(&mut battle, begin.clone());
        act(&mut battle, Action::ChooseSourceCounterAmount { amount: 4 });
        act(
            &mut battle,
            Action::ChooseTarget {
                target: Target::Card(siege),
            },
        );
        let mut sparse = game.clone();
        sparse.add_counter(source, CounterKind::Loyalty, 1_000_000_000);
        act(&mut sparse, begin.clone());
        assert_eq!(
            sparse.source_counter_choice().unwrap().values,
            Some(vec![2, 4, 6])
        );

        act(&mut game, begin);
        let domain = game.source_counter_choice().unwrap();
        assert_eq!(domain.values, Some(vec![2, 4]));
        for amount in [0, 1, 3, 5, 6] {
            reject(&mut game, Action::ChooseSourceCounterAmount { amount });
        }
        let saved = game.snapshot();
        let select = Action::ChooseSourceCounterAmount { amount: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &select)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(indexed.snapshot(), game.snapshot());
        for wrong in [enemy, land, instant, expensive] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(wrong),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(boots),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
        let mut stale = game.clone();
        stale.move_object(boots, Zone::Exile);
        stale.move_object(boots, Zone::Graveyard);
        settle(&mut stale);
        assert!(copies(&stale, "Swiftfoot Boots").is_empty());
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(matches!(game.state.pending, Pending::EntryTimestamp { .. }));
        while matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(boots).zone, Zone::Exile);
        let created = copies(&game, "Swiftfoot Boots");
        assert_eq!(created.len(), 2);
        for &token in &created {
            assert!(game.has_subtype(token, "Equipment"));
            assert!(!game.has_subtype(token, "Nightmare"));
            assert_eq!(game.current_kinds(token), 16);
            assert_eq!(game.object_view(token).controller, player);
        }
        game.state.step = Step::Main2;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.step, Step::End);
        settle(&mut game);
        assert_eq!(copies(&game, "Swiftfoot Boots"), created);

        game.restore(&saved).unwrap();
        assert_eq!(
            game.source_counter_choice().unwrap().values,
            Some(vec![2, 4])
        );
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
        assert_eq!(game.object_view(boots).zone, Zone::Graveyard);
    }
}
