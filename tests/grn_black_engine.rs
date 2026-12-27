//! Shared rules exercised by Guilds of Ravnica artifacts and black cards.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const CREATURES_IN_OWN_GRAVEYARD: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});

const COLOR_AND_MANA_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchColorsAtMostManaValue {
            colors: 4,
            maximum: AmountValue::Stat(CREATURES_IN_OWN_GRAVEYARD),
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn color_and_mana_search_samples_its_casters_graveyard_and_reveals_only_the_find() {
    let source = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(source, &COLOR_AND_MANA_SEARCH)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let black = put(&mut game, player, "Dead Weight", Zone::Library);
        let multicolored = put(&mut game, player, "Bedevil", Zone::Library);
        let red = put(&mut game, player, "Shock", Zone::Library);
        let too_dear = put(&mut game, player, "Goremand", Zone::Library);
        let graves = ["Bear Cub", "Hill Giant", "Warden of Evos Isle"]
            .map(|name| put(&mut game, player, name, Zone::Graveyard));
        put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
        put(&mut game, player, "Shock", Zone::Graveyard);

        let spell = spawn(&mut game, player, source, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        let mut smaller = game.clone();
        smaller.move_object(graves[0], Zone::Exile);
        act(&mut smaller, Action::Pass);
        reject(&mut smaller, Action::ChooseSearch { card: multicolored });
        assert!(
            smaller
                .legal_actions()
                .contains(&Action::ChooseSearch { card: black })
        );

        act(&mut game, Action::Pass);
        assert!(game.observe(opponent).search_choice.is_none());
        for illegal in [red, too_dear] {
            reject(&mut game, Action::ChooseSearch { card: illegal });
        }
        let select = Action::ChooseSearch { card: multicolored };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == select)
            .unwrap();
        let mut raw = game.clone();
        act(&mut raw, select);
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        assert_eq!(game.object_view(multicolored).zone, Zone::Hand);
        let opposing_view = game.observe(opponent);
        assert!(
            opposing_view
                .known_hand
                .contains(&game.object_ref(multicolored))
        );
        assert!(
            opposing_view
                .objects
                .iter()
                .all(|object| object.id != black)
        );
    }
}

const COUNTERS_AND_MANA_X: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[
            Instruction::ActivationXWithSourceCounters {
                kind: CounterKind::PlusOne,
            },
            Instruction::DamageScaled(AmountValue::ChosenX),
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_activation_x_reserves_the_same_number_of_counters_and_mana() {
    let card = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(card, &COUNTERS_AND_MANA_X)]);
    let player = Player::P0;
    let opponent = player.other();
    for (mana, counters) in [(3, 2), (2, 3)] {
        let mut game = scenario(player);
        let body = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(body, CounterKind::PlusOne, counters);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, mana];
        act(
            &mut game,
            Action::AnnounceActivate {
                card: body,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );

        let domain = game.x_choice().unwrap();
        assert_eq!(
            domain.intervals,
            vec![XInterval {
                minimum: 0,
                maximum: 2
            }]
        );
        reject(&mut game, Action::ChooseX { value: 3 });
        let action = Action::ChooseX { value: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|choice| *choice == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.counter_count(body, CounterKind::PlusOne), counters);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        pay(&mut game);
        assert_eq!(game.counter_count(body, CounterKind::PlusOne), counters - 2);
        assert_eq!(game.state.players[player.index()].mana[5], mana - 2);
        assert!(game.object_view(body).tapped);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 18);
    }
}

const MULTICOLORED_CREATURE_MANA: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 1, 1, 0, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::MulticoloredCreaturePlusOneCounter,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn spend_tagged_entry_mana(game: &mut Game, player: Player, spend: bool) {
    while let Some(range) = game.legal_action_space().mana_lot_spend {
        let tagged = game.observe(player).mana_lots.iter().any(|lot| {
            lot.lot == range.lot
                && lot.spell_bonus == ManaSpellBonusView::MulticoloredCreaturePlusOneCounter
        });
        act(
            game,
            Action::ChooseManaLotSpend {
                amount: if tagged == spend {
                    range.maximum
                } else {
                    range.minimum
                },
            },
        );
    }
}

#[test]
fn unrestricted_tagged_mana_only_awards_counters_for_actual_multicolored_creature_payments() {
    let producer = Card::from_name("Evolving Wilds").unwrap();
    let _rules = fixture_rules::activate(&[(producer, &MULTICOLORED_CREATURE_MANA)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0, 0, 1, 1, 1, 0];
        let land = spawn(&mut game, player, producer, Zone::Battlefield);
        choose(&mut game, |action| {
            matches!(action,
                Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == land)
        });
        game.move_object(land, Zone::Exile);

        let gold = put(&mut game, player, "Dreadhorde Butcher", Zone::Hand);
        let mono = put(&mut game, player, "Bear Cub", Zone::Hand);
        let removal = put(&mut game, player, "Bedevil", Zone::Hand);
        let opposing_creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        for (card, payment, target, expected) in [
            (gold, [0, 0, 1, 1, 0, 0], None, 2),
            (mono, [0, 0, 0, 1, 1, 0], None, 0),
            (
                removal,
                [0, 0, 2, 1, 0, 0],
                Some(Target::Card(opposing_creature)),
                0,
            ),
        ] {
            let mut paid = game.clone();
            act(&mut paid, Action::AnnounceCast { card });
            if let Some(target) = target {
                act(&mut paid, Action::ChooseTarget { target });
            }
            act(&mut paid, Action::PayCosts { payment });
            let checkpoint = paid.snapshot();
            let mut ordinary = paid.clone();
            spend_tagged_entry_mana(&mut paid, player, true);
            spend_tagged_entry_mana(&mut ordinary, player, false);

            let counters = paid.observe(player).cast_entry_counters;
            assert_eq!(counters.iter().map(|row| row.amount).sum::<u64>(), expected);
            assert!(ordinary.observe(player).cast_entry_counters.is_empty());
            if card == gold {
                assert_eq!(counters[0].spell, paid.object_ref(card));
                settle(&mut paid);
                settle(&mut ordinary);
                assert_eq!(paid.counter_count(card, CounterKind::PlusOne), expected);
                assert_eq!(ordinary.counter_count(card, CounterKind::PlusOne), 0);
                paid.restore(&checkpoint).unwrap();
                spend_tagged_entry_mana(&mut paid, player, false);
                settle(&mut paid);
                assert_eq!(paid.snapshot(), ordinary.snapshot());
            }
        }
    }
}

const SACRIFICE_CREATURE_OR_PLANESWALKER_ELSE_DISCARD: Instruction =
    Instruction::EachPlayerSacrificesOneOfKindsElseDiscards(1 | PLANESWALKER_KIND as u8);

const SACRIFICE_OR_DISCARD_BODY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[SACRIFICE_CREATURE_OR_PLANESWALKER_ELSE_DISCARD],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_or_planeswalker_sacrifices_precede_discards_and_use_active_player_order() {
    let source = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(source, &SACRIFICE_OR_DISCARD_BODY)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut game = scenario(active);
        let body = spawn(&mut game, active, source, Zone::Hand);
        let walker = put(
            &mut game,
            other,
            "Domri, Anarch of Bolas",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 3);
        let land = put(&mut game, other, "Forest", Zone::Battlefield);
        let discard = put(&mut game, other, "Opt", Zone::Hand);
        let active_hand = put(&mut game, active, "Shock", Zone::Hand);
        let removal = put(&mut game, active, "Hero's Downfall", Zone::Hand);
        cast(&mut game, body, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let checkpoint = game.snapshot();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(active));
        reject(&mut game, Action::Discard { card: active_hand });
        let take_body = Action::Sacrifice {
            object: game.object_ref(body),
        };
        act(&mut game, take_body.clone());
        assert_eq!(game.actor(), Some(other));
        assert_eq!(game.object_view(body).zone, Zone::Battlefield);
        reject(&mut game, Action::Discard { card: discard });
        let take_land = Action::Sacrifice {
            object: game.object_ref(land),
        };
        reject(&mut game, take_land);
        let take_walker = Action::Sacrifice {
            object: game.object_ref(walker),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|choice| *choice == take_walker)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(other, game.revision(), index).unwrap();
        act(&mut game, take_walker);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(body).zone, Zone::Graveyard);
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(game.object_view(discard).zone, Zone::Hand);

        game.restore(&checkpoint).unwrap();
        cast(&mut game, removal, Some(Target::Card(walker)));
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        act(&mut game, take_body);
        assert_eq!(game.object_view(body).zone, Zone::Graveyard);
        assert_eq!(game.actor(), Some(other));
        assert!(game.observe(active).effect_discards.is_empty());
        act(&mut game, Action::Discard { card: discard });
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(active_hand).zone, Zone::Hand);
    }
}

const ORDERED_GRAVEYARD_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnGraveyardCreaturesOnePerManaValue(&[
            1, 2, 3,
        ])],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_mana_value_graveyard_groups_skip_empty_values_and_enter_together() {
    let source = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &ORDERED_GRAVEYARD_RETURN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let anchor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, player, "Llanowar Elves", Zone::Graveyard);
        let alternate = put(&mut game, player, "Rustvine Cultivator", Zone::Graveyard);
        let other_owner = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
        let noncreature = put(&mut game, player, "Negate", Zone::Graveyard);
        let mimic = put(
            &mut game,
            player,
            "Glasspool Mimic // Glasspool Shore",
            Zone::Graveyard,
        );
        let third = put(&mut game, player, "Warden of Evos Isle", Zone::Graveyard);
        let spell = spawn(&mut game, player, source, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let pick = |game: &Game, card| Action::ChooseEffectObject {
            object: game.object_ref(card),
        };
        let first_pick = pick(&game, first);
        let alternate_pick = pick(&game, alternate);
        let mimic_pick = pick(&game, mimic);
        let third_pick = pick(&game, third);
        let other_owner_pick = pick(&game, other_owner);
        let noncreature_pick = pick(&game, noncreature);
        assert!(game.legal_actions().contains(&alternate_pick));
        reject(&mut game, mimic_pick.clone());
        reject(&mut game, other_owner_pick);
        reject(&mut game, noncreature_pick);
        reject(&mut game, Action::FinishEffectChoice);
        act(&mut game, first_pick);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        reject(&mut game, alternate_pick);
        assert!(game.legal_actions().contains(&third_pick));
        let checkpoint = game.snapshot();

        let index = game
            .legal_actions()
            .iter()
            .position(|choice| *choice == mimic_pick)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, mimic_pick);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let illegal_copy = Action::ChooseEntryCopy {
            object: Some(game.object_ref(first)),
        };
        reject(&mut game, illegal_copy);
        let legal_copy = Action::ChooseEntryCopy {
            object: Some(game.object_ref(anchor)),
        };
        act(&mut game, legal_copy);
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(mimic).name, "Hill Giant");
        assert_eq!(game.object_view(third).zone, Zone::Graveyard);

        game.restore(&checkpoint).unwrap();
        act(&mut game, third_pick);
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(third).zone, Zone::Battlefield);
        assert_eq!(game.object_view(mimic).zone, Zone::Graveyard);
    }
}
