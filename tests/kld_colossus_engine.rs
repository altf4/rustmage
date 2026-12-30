//! The noncreature-artifact reduction and its independent graveyard activation.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::TotalManaValue(CountFilter {
            exclude: CREATURE_KIND,
            ..CountFilter::controlled(ARTIFACT_KIND)
        }),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const COLOSSUS: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter::ARTIFACT,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
const SACRIFICE_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 2,
        ]))],
    )],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn announce_activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pay_automatically(game: &mut Game, actor: Player, generic: u32) {
    let observation = game.observe(actor);
    let attempt = observation.attempt.unwrap();
    assert_eq!(attempt.locked_cost.unwrap().generic, generic);
    let revision = game.revision();
    let options = AutoTapOptions {
        allow_treasure: false,
        ..AutoTapOptions::default()
    };
    let initial = game.snapshot();
    let plan = game
        .plan_mana_payment(actor, revision, attempt.attempt_id, &options)
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed, "{plan:?}");
    assert_eq!(game.snapshot(), initial);
    let mut raw = game.clone();
    let mut indexed = game.clone();
    for action in &plan.actions {
        let actor = raw.actor().unwrap();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|offered| offered == action)
            .unwrap();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        raw.apply(actor, action.clone()).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
    let paid = game
        .auto_pay_mana(actor, revision, attempt.attempt_id, &options)
        .unwrap();
    assert_eq!(paid, plan);
    assert_eq!(game.snapshot(), raw.snapshot());
    indexed.restore(&initial).unwrap();
    assert_eq!(indexed.snapshot(), initial);
}

#[test]
fn current_types_and_control_determine_unfloated_funding_in_both_seats() {
    let card = named("Darksteel Colossus");
    let _rules = fixture_rules::activate(&[(card, &COLOSSUS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let source = spawn(&mut game, player, card, Zone::Hand);
        let land = put(&mut game, player, "Darksteel Citadel", Zone::Battlefield);
        let vehicle = put(&mut game, player, "Irontread Crusher", Zone::Battlefield);
        let artifact_creature = put(&mut game, player, "Clockwork Servant", Zone::Battlefield);
        let enchantment = put(&mut game, player, "Impact Tremors", Zone::Battlefield);
        let pilot = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(
            &mut game,
            player.other(),
            "Hedron Archive",
            Zone::Battlefield,
        );
        let cast = Action::AnnounceCast { card: source };
        reject(&mut game, cast.clone());
        put(
            &mut game,
            player,
            "Encroaching Mycosynth",
            Zone::Battlefield,
        );
        game.create_tokens(player, Card::from_catalogue_id(5302), 1, false);
        assert_ne!(game.object_view(enchantment).kinds & ARTIFACT_KIND, 0);
        assert_ne!(game.object_view(artifact_creature).kinds & CREATURE_KIND, 0);
        let mut uncrewed = game.clone();
        act(&mut uncrewed, cast.clone());
        pay_automatically(&mut uncrewed, player, 1);
        assert!(uncrewed.object_view(land).tapped);
        settle(&mut uncrewed);
        assert_eq!(uncrewed.object_view(source).zone, Zone::Battlefield);

        act(&mut game, announce_activation(vehicle));
        let object = game.object_ref(pilot);
        act(&mut game, Action::ChooseCrewer { object });
        act(&mut game, Action::FinishCrew);
        settle(&mut game);
        assert_ne!(game.object_view(vehicle).kinds & CREATURE_KIND, 0);
        reject(&mut game, cast.clone());
        for _ in 0..4 {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        act(&mut game, cast);
        pay_automatically(&mut game, player, 5);
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    }
}

#[test]
fn sacrificing_a_mana_artifact_during_payment_keeps_the_announced_discount() {
    let card = named("Darksteel Colossus");
    let stone = named("Mind Stone");
    let _rules = fixture_rules::activate(&[(card, &COLOSSUS), (stone, &SACRIFICE_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = spawn(&mut game, player, card, Zone::Hand);
    let spent = spawn(&mut game, player, stone, Zone::Battlefield);
    let lotus = put(&mut game, player, "Gilded Lotus", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    pay_automatically(&mut game, player, 4);
    assert!(game.object_view(lotus).tapped);
    assert_eq!(game.object_view(spent).zone, Zone::Graveyard);
    assert_eq!(
        game.state.players[player.index()].mana.iter().sum::<u32>(),
        1
    );
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn the_graveyard_ability_pays_with_two_distinct_controlled_artifacts() {
    let card = named("Darksteel Colossus");
    let _rules = fixture_rules::activate(&[(card, &COLOSSUS)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Graveyard);
    let land = put(&mut game, player, "Darksteel Citadel", Zone::Battlefield);
    let wrong_type = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let wrong_player = put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
    reject(&mut game, announce_activation(source));
    let creature = put(&mut game, player, "Clockwork Servant", Zone::Battlefield);
    act(&mut game, announce_activation(source));
    let choose_cost = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    for invalid in [source, wrong_type, wrong_player] {
        let action = choose_cost(&game, invalid);
        reject(&mut game, action);
    }
    let first = choose_cost(&game, land);
    act(&mut game, first.clone());
    reject(&mut game, first);
    assert!(game.on_battlefield(land));
    assert!(game.on_battlefield(creature));
    let second = choose_cost(&game, creature);
    act(&mut game, second);
    if game
        .legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        act(&mut game, Action::FinishAdditionalCostGroup);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
}

#[test]
fn noncreature_artifact_mana_value_is_shared_across_the_wide_cast_menu() {
    fn menu(width: usize, card: Card) -> usize {
        let player = Player::P0;
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let mut casts = Vec::new();
        for _ in 0..width {
            put(&mut game, player, "Mind Stone", Zone::Battlefield);
            put(&mut game, player, "Clockwork Servant", Zone::Battlefield);
            put(
                &mut game,
                player.other(),
                "Hedron Archive",
                Zone::Battlefield,
            );
            casts.push(spawn(&mut game, player, card, Zone::Hand));
        }
        Game::take_total_mana_value_rows();
        let offered = game.legal_actions();
        let rows = Game::take_total_mana_value_rows();
        assert!(rows > 0);
        assert!(
            casts
                .into_iter()
                .all(|id| offered.contains(&Action::AnnounceCast { card: id }))
        );
        rows
    }
    let card = named("Darksteel Colossus");
    let _rules = fixture_rules::activate(&[(card, &COLOSSUS)]);
    let narrow = menu(8, card);
    let wide = menu(32, card);
    assert!(
        wide <= 5 * narrow,
        "artifact mana-value work grew {narrow} to {wide}"
    );
}

#[test]
fn wide_cast_pricing_shares_devotion_and_named_type_inputs() {
    fn composed_menu(width: usize, colossus: Card) -> (usize, usize) {
        let player = Player::P0;
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        put(&mut game, player, "Mirror Box", Zone::Battlefield);
        put(&mut game, player, "Hedron Archive", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Encroaching Mycosynth",
            Zone::Battlefield,
        );
        for _ in 0..(3 * width) {
            put(&mut game, player.other(), "Forest", Zone::Battlefield);
        }
        for _ in 0..width {
            put(&mut game, player, "Heliod, Sun-Crowned", Zone::Battlefield);
        }
        let ships: Vec<_> = (0..width)
            .map(|_| {
                put(
                    &mut game,
                    player,
                    "Phoenix Fleet Airship",
                    Zone::Battlefield,
                )
            })
            .collect();
        for &ship in &ships {
            assert_eq!(
                game.object_view(ship).kinds & CREATURE_KIND != 0,
                width >= 8
            );
        }
        let casts: Vec<_> = (0..width)
            .map(|_| spawn(&mut game, player, colossus, Zone::Hand))
            .collect();
        Game::take_devotion_rows();
        Game::take_named_type_condition_rows();
        let space = game.legal_action_space();
        let manual = space.manual_actions;
        let offered = space.choices;
        let devotion = Game::take_devotion_rows();
        let named = Game::take_named_type_condition_rows();
        assert!(devotion > 0 && named > 0);
        assert!(
            casts
                .iter()
                .all(|&id| offered.contains(&Action::AnnounceCast { card: id })),
            "width {width}: {} offers, manual {manual}, devotion work {devotion}, named-type work {named}, discount {}",
            offered.len(),
            game.stat_value(
                StatValue::TotalManaValue(CountFilter {
                    exclude: CREATURE_KIND,
                    ..CountFilter::controlled(ARTIFACT_KIND)
                }),
                game.object_ref(casts[0]),
                player,
            ),
        );
        let last = Action::AnnounceCast {
            card: *casts.last().unwrap(),
        };
        act(&mut game, last);
        assert_eq!(
            game.observe(player)
                .attempt
                .unwrap()
                .locked_cost
                .unwrap()
                .generic,
            0
        );
        pay(&mut game);
        settle(&mut game);
        assert!(game.on_battlefield(*casts.last().unwrap()));
        (devotion, named)
    }
    // These two fixtures retain exactly the type rules being priced and their
    // physical names and costs. Their independent activated abilities are
    // exercised by their owning suites, outside this cast-menu measurement.
    const GOD: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::WHITE,
                minimum: 5,
            }],
        }],
        ..CardRules::EMPTY
    };
    const SHIP: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceArtifactCreatureWhileControlNamed {
                    name: "Phoenix Fleet Airship",
                    minimum: 8,
                },
            ],
        }],
        extras: &CardExtras {
            vehicle_stats: Some(Stats {
                power: 4,
                toughness: 4,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let card = named("Darksteel Colossus");
    let _rules = fixture_rules::activate(&[
        (card, &COLOSSUS),
        (named("Heliod, Sun-Crowned"), &GOD),
        (named("Phoenix Fleet Airship"), &SHIP),
    ]);
    let narrow = composed_menu(6, card);
    let wide = composed_menu(24, card);
    assert!(
        wide.0 <= 5 * narrow.0,
        "devotion work grew {} to {}",
        narrow.0,
        wide.0
    );
    assert!(
        wide.1 <= 5 * narrow.1,
        "named type work grew {} to {}",
        narrow.1,
        wide.1
    );
}
