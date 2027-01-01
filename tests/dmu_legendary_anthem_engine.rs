//! Live legendary creature bonuses in actual and projected worlds.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    characteristic_layers::AnimationTypeMode,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};

const ANTHEM: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledLegendaryCreatureScaling {
            value: StatValue::LegendaryCreaturesYouControl,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

const ANIMATION: AnimationSpec = AnimationSpec {
    artifact: false,
    creature_types: AnimationCreatureTypes::Unchanged,
    base: None,
    keywords: Keywords::NONE,
    duration: AnimationDuration::EndOfTurn,
};

#[test]
fn legendary_creature_recipients_and_counts_follow_live_characteristics_and_control() {
    let definition = Card::from_name("Hajar, Loyal Bodyguard").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ANTHEM)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Hand);
        let ally = put(
            &mut game,
            player,
            "Loran of the Third Path",
            Zone::Battlefield,
        );
        let enemy = put(
            &mut game,
            player.other(),
            "Bristly Bill, Spine Sower",
            Zone::Battlefield,
        );
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let artifact = put(&mut game, player, "The Endstone", Zone::Battlefield);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(stats(&game, source), (7, 7));
        assert_eq!(stats(&game, ally), (4, 3));
        assert_eq!(stats(&game, bear), (2, 2));
        assert_eq!(stats(&game, enemy), (2, 2));

        let mut transferred = game.clone();
        transferred.record_control(transferred.object_ref(source), player.other(), None);
        assert_eq!(stats(&transferred, source), (7, 7));
        assert_eq!(stats(&transferred, ally), (2, 1));
        assert_eq!(stats(&transferred, enemy), (4, 4));

        game.change_object_form(
            game.object_ref(bear),
            ANIMATION,
            AnimationTypeMode::AddLegendary,
        );
        assert_eq!(stats(&game, bear), (5, 5));
        game.change_object_form(
            game.object_ref(artifact),
            AnimationSpec {
                base: Some((3, 3)),
                ..ANIMATION
            },
            AnimationTypeMode::AddCreature,
        );
        assert_eq!(stats(&game, source), (9, 9));
        assert_eq!(stats(&game, artifact), (7, 7));

        game.phase_out_batch(&[ally]);
        assert_eq!(stats(&game, source), (8, 8));
        game.phase_in_for_untap(player);
        assert_eq!(stats(&game, source), (9, 9));
        let provider = game.object_ref(source);
        game.remove_abilities_exact(&[provider], provider, player, AnimationDuration::Permanent);
        assert_eq!(stats(&game, source), (5, 5));
        assert_eq!(stats(&game, artifact), (3, 3));
    }
}

#[test]
fn funding_projection_keeps_the_provider_and_recounts_staged_entries() {
    let definition = Card::from_name("Hajar, Loyal Bodyguard").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ANTHEM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    let entrant = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
    let goal = FundingGoal {
        actor: player,
        source: None,
        reserve: None,
        required: [0; 6],
        generic: 0,
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(world.resources.iter().any(|row| row.id == source));
    assert_eq!(world.power(source), 6);
    assert!(world.after_entries(
        vec![game.entry_move(entrant, Zone::Battlefield, false)],
        &[],
        &mut |next| {
            assert_eq!(next.power(source), 7);
            assert_eq!(next.power(entrant), 14);
            true
        }
    ));
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    assert_eq!(stats(&game, source), (6, 6));
}

#[test]
fn legendary_scaling_shares_the_first_count_and_preserves_order_across_providers() {
    let definition = Card::from_name("Hajar, Loyal Bodyguard").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ANTHEM)]);
    let p = Player::P0;
    for (sources, width) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        // Multiple copies can be present before SBAs or with the legend rule suspended.
        let mut game = scenario(p);
        let providers: Vec<_> = (0..sources)
            .map(|_| spawn(&mut game, p, definition, Zone::Battlefield))
            .collect();
        let allies: Vec<_> = (0..width)
            .map(|_| put(&mut game, p, "Yargle, Glutton of Urborg", Zone::Battlefield))
            .collect();
        let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let total = sources + width;
        for attacking in [false, true] {
            if attacking {
                for &card in providers.iter().chain(&allies) {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    });
                }
            }
            let limit = 200 * game.state.objects.len();
            Game::limit_next_legality_check(limit);
            game.check_work(|| ability_evaluation::evaluate_abilities(&game))
                .expect("one ability evaluation");
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(limit);
            game.check_work(|| {
                let query = game.characteristic_query();
                for &card in &allies {
                    assert_eq!(query.stats(card).power, 9 + total * sources);
                }
                for &card in &providers {
                    assert_eq!(query.stats(card).toughness, 5 + total * sources);
                }
                assert_eq!(query.stats(bear).power, 2);
            })
            .expect("one shared count and one indexed stat query");
            let (visits, walks) = Game::take_layered_stat_work();
            assert_eq!(walks, 1, "one count even for the first queried legend");
            assert!(
                visits <= 3 * game.state.objects.len(),
                "{visits} source visits"
            );
        }
        game.change_controller(game.object_ref(providers[0]), p.other());
        assert_eq!(game.stats(allies[0]).power, 9 + (total - 1) * (sources - 1));
        assert_eq!(game.stats(providers[0]).power, 6);
    }
}

#[test]
fn legendary_bonus_per_other_excludes_the_recipient_and_rechecks_each_group() {
    const OTHER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::ControlledLegendaryCreatureBonusPerOther(Stats {
                    power: 1,
                    toughness: 1,
                }),
            ],
        }],
        ..CardRules::EMPTY
    };
    const LOCAL: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
        aura: Some(AuraSpec::CREATURE),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::attached(StatValue::Fixed(1), -2, -2),
            )],
        }],
        ..CardRules::EMPTY
    };
    let card = Card::from_name("The Endstone").unwrap();
    let weight = Card::from_name("Dead Weight").unwrap();
    let _rules = fixture_rules::activate(&[(card, &OTHER), (weight, &LOCAL)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let left = spawn(&mut game, p, card, Zone::Battlefield);
    let first = put(&mut game, p, "Yargle, Glutton of Urborg", Zone::Battlefield);
    // A signed local contribution separates two identical shared effects.
    let debuff = spawn(&mut game, p, weight, Zone::Battlefield);
    game.reattach_battlefield_aura(game.object_ref(debuff), game.object_ref(first));
    let right = spawn(&mut game, p, card, Zone::Battlefield);
    let second = put(&mut game, p, "Krenko, Mob Boss", Zone::Battlefield);
    let opponent = put(
        &mut game,
        p.other(),
        "Yargle, Glutton of Urborg",
        Zone::Battlefield,
    );
    let stats_now = |g: &Game| {
        let q = g.characteristic_query().with_stat_provider_index();
        [first, second, left, opponent].map(|id| q.stats(id).power)
    };
    assert_eq!(stats_now(&game), [9, 5, 0, 9]);
    game.change_object_form(
        game.object_ref(left),
        AnimationSpec {
            base: Some((3, 3)),
            ..ANIMATION
        },
        AnimationTypeMode::AddCreature,
    );
    assert_eq!(stats_now(&game), [11, 7, 7, 9]);
    let checkpoint = game.snapshot();
    game.remove_abilities_exact(
        &[game.object_ref(right)],
        game.object_ref(first),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert_eq!(stats_now(&game), [9, 5, 5, 9]);
    game.change_controller(game.object_ref(left), p.other());
    assert_eq!(stats_now(&game), [7, 3, 4, 10]);
    game.restore(&checkpoint).unwrap();
    assert_eq!(stats_now(&game), [11, 7, 7, 9]);
}
