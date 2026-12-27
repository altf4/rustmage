//! Exact live-stat and previous-turn checks used by Rivals white rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const HOPE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtLeastStat(StatValue::ControllerLife),
        })),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};

const UPKEEP_LOSS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::LostLifeLastTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn target_power_uses_casters_life_at_selection_and_on_resolution() {
    let player = Player::P0;
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &HOPE)]);
    let mut game = scenario(player);
    game.state.players[player.index()].life = 4;
    let exile = spawn(&mut game, player, spell, Zone::Hand);
    let gain = put(&mut game, player, "Revitalize", Zone::Hand);
    let equal = put(
        &mut game,
        player.other(),
        "Baloth Gorger",
        Zone::Battlefield,
    );
    let weaker = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );

    act(&mut game, Action::AnnounceCast { card: exile });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(weaker),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let mut before_gain = game.clone();
    settle(&mut before_gain);
    assert_eq!(before_gain.object_view(equal).zone, Zone::Exile);

    cast(&mut game, gain, None);
    settle(&mut game);
    assert_eq!(game.observe(player).players[player.index()].life, 7);
    assert_eq!(game.object_view(equal).zone, Zone::Battlefield);
    assert_eq!(game.object_view(exile).zone, Zone::Graveyard);
}

#[test]
fn upkeep_checks_last_turns_gross_life_loss_for_the_source_controller() {
    let player = Player::P0;
    let witness = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(witness, &UPKEEP_LOSS)]);
    let mut game = scenario(player);
    let first_turn = game.state.turn;
    let ours = spawn(&mut game, player, witness, Zone::Battlefield);
    let theirs = spawn(&mut game, player.other(), witness, Zone::Battlefield);
    let loss = put(&mut game, player, "Shock", Zone::Hand);
    let gain = put(&mut game, player, "Revitalize", Zone::Hand);
    let beginning_life = game.observe(player).players[player.index()].life;

    cast(&mut game, loss, Some(Target::Player(player)));
    settle(&mut game);
    cast(&mut game, gain, None);
    settle(&mut game);
    assert_eq!(
        game.observe(player).players[player.index()].life,
        beginning_life + 1
    );

    for turn in [first_turn + 1, first_turn + 2] {
        for _ in 0..128 {
            if game.state.turn == turn && game.state.step == Step::Main1 {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::PutTrigger { .. }
                )
            });
        }
        assert_eq!(game.state.turn, turn);
        assert_eq!(game.state.step, Step::Main1);
        assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(theirs, CounterKind::PlusOne), 0);
        assert_eq!(
            game.observe(player).players[player.index()].lost_life_last_turn,
            turn == first_turn + 1
        );
    }
}

#[test]
fn signed_power_choice_shares_one_stat_provider_index_across_a_wide_menu() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Destined Confrontation", Zone::Hand);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let negative = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[negative as usize].growth.power = -4;
    let rats: Vec<_> = (0..48)
        .map(|_| put(&mut game, player, "Rat Colony", Zone::Battlefield))
        .collect();
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let pick = |game: &Game, id| Action::ChooseEffectObject {
        object: game.object_ref(id),
    };
    let _ = Game::take_layered_stat_work();
    let actions = game.legal_actions();
    let (providers, _) = Game::take_layered_stat_work();
    assert!(
        providers <= rats.len() * 6,
        "visited {providers} stat providers for {} Rats",
        rats.len()
    );
    assert!(rats.iter().all(|&rat| !actions.contains(&pick(&game, rat))));
    for selected in [giant, bear] {
        let action = pick(&game, selected);
        act(&mut game, action);
    }
    reject(&mut game, Action::FinishEffectChoice);
    let action = pick(&game, negative);
    act(&mut game, action);
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.actor(), Some(player.other()));
    assert_eq!(game.object_view(rats[0]).zone, Zone::Battlefield);
    act(&mut game, Action::FinishEffectChoice);
    for id in [giant, bear, negative] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert!(
        rats.iter()
            .all(|&id| game.object_view(id).zone == Zone::Graveyard)
    );
}

const LAND_NAMES: StatExpr = StatExpr {
    value: StatValue::DistinctNames(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 2,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    }),
    multiplier: 1,
    offset: 0,
};
const LAND_CDA: DynamicStats = DynamicStats {
    power: Some(LAND_NAMES),
    toughness: Some(LAND_NAMES),
};
const NAME_SCALING_ARTIFACT: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, LAND_CDA)],
    }],
    extras: &rustmage_core::cards::authored::CardExtras {
        dynamic_stats: Some(LAND_CDA),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn distinct_controlled_land_names_are_live_and_shared_across_all_zone_cdas() {
    let artifact = Card::from_name("Meteor Golem").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &NAME_SCALING_ARTIFACT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    for name in ["Forest", "Forest", "Zhalfirin Void", "Memorial to Folly"] {
        put(&mut game, player, name, Zone::Battlefield);
    }
    let enemy = put(&mut game, player.other(), "Island", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Graveyard);
    let copyland = put(&mut game, player, "Echoing Deeps", Zone::Hand);
    let hand = spawn(&mut game, player, artifact, Zone::Hand);
    let graveyard = spawn(&mut game, player.other(), artifact, Zone::Graveyard);
    let copies: Vec<_> = (0..48)
        .map(|_| spawn(&mut game, player, artifact, Zone::Battlefield))
        .collect();

    assert_eq!(game.stats(hand), Stats::from(3));
    assert_eq!(game.stats(graveyard), Stats::from(1));
    act(&mut game, Action::PlayLand { card: copyland });
    let mut original_name = game.clone();
    act(&mut original_name, Action::ChooseEntryCopy { object: None });
    assert_eq!(original_name.stats(hand), Stats::from(4));
    let copied = game.object_ref(forest);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(copied),
        },
    );
    assert_eq!(game.object_view(copyland).name, "Forest");
    assert_eq!(game.stats(hand), Stats::from(3));
    game.record_control(game.object_ref(enemy), player, None);
    game.refresh_controllers_after(None);

    let arena = game.state.objects.len();
    let _ = Game::take_relation_reads();
    let _ = Game::take_layered_stat_work();
    let query = game.characteristic_query().with_stat_provider_index();
    for id in copies.iter().copied().chain([hand]) {
        assert_eq!(query.stats(id), Stats::from(4));
    }
    assert_eq!(query.stats(graveyard), Stats::from(0));
    let reads = Game::take_relation_reads();
    let (providers, _) = Game::take_layered_stat_work();
    assert!(
        reads <= arena * 3,
        "visited {reads} arena rows with {arena} objects"
    );
    assert!(
        providers <= copies.len() * 4,
        "visited {providers} stat providers for {} copies",
        copies.len()
    );
}
