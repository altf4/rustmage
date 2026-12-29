//! Pre-event subtype union and legendary creature death receipts.
use crate::support::*;
use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OUTLAWS: &[&str] = &["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"];
const DRAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: OUTLAWS,
            relation: CastRelation::You,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
const OUTLAW_TYPE_CHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::AddCreatureTypes {
            subject: Subject::Targets,
            types: &["Assassin", "Rogue"],
        }],
    ),
    ..CardRules::EMPTY
};
const LEGENDARY_DEATH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            legendary: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        program: &[Instruction::Damage(AmountValue::DeathEventPower)],
    }],
    ..CardRules::EMPTY
};

fn resolve(g: &mut Game, victim: Player) {
    for _ in 0..40 {
        match g.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(g, |action| matches!(action, Action::PutTrigger { .. }))
            }
            Pending::Targets { .. } => act(
                g,
                Action::ChooseTarget {
                    target: Target::Player(victim),
                },
            ),
            Pending::Priority if g.state.stack.is_empty() && g.state.resolving.is_none() => return,
            Pending::Priority => act(g, Action::Pass),
            ref other => panic!("unexpected death trigger state {other:?}"),
        }
    }
    panic!("death trigger resolution exceeded 40 actions");
}

#[test]
fn a_dual_outlaw_and_the_observer_each_drain_once_on_simultaneous_death() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DRAIN),
        (Card::GiantGrowth, &OUTLAW_TYPE_CHANGE),
    ]);
    let player = Player::P1;
    let mut g = scenario(player);
    let observer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let outlaw = put(&mut g, player, "Goblin Piker", Zone::Battlefield);
    put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let opposing_outlaw = put(&mut g, player.other(), "Goblin Piker", Zone::Battlefield);
    let sweep = put(&mut g, player, "Day of Judgment", Zone::Hand);
    for creature in [observer, outlaw, opposing_outlaw] {
        let change = put(&mut g, player, "Giant Growth", Zone::Hand);
        cast(&mut g, change, Some(Target::Card(creature)));
        settle(&mut g);
        assert!(g.has_subtype(creature, "Assassin"));
        assert!(g.has_subtype(creature, "Rogue"));
    }

    cast(&mut g, sweep, None);
    resolve(&mut g, player.other());
    assert_eq!(g.state.objects[observer as usize].zone, Zone::Graveyard);
    assert_eq!(g.state.players[player.index()].life, 22);
    assert_eq!(g.state.players[player.other().index()].life, 18);
}

fn make_legendary(g: &mut Game, id: CardId) {
    let mut copy = CopyRecipe::new(g.state.objects[id as usize].card);
    copy.overrides = Some(CopyOverrides {
        legendary: Some(true),
        ..CopyOverrides::NONE
    });
    g.apply_temporary_copy(g.object_ref(id), copy, CopyDeadline::EndOfTurn);
    assert!(g.object_view(id).is_legendary());
}

#[test]
fn legendary_death_uses_departure_power_and_chooses_a_legal_opponent() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Ghost Vacuum").unwrap(), &LEGENDARY_DEATH)]);
    let player = Player::P0;
    let mut root = scenario(player);
    put(&mut root, player, "Ghost Vacuum", Zone::Battlefield);
    let high = put(&mut root, player, "Goblin Piker", Zone::Battlefield);
    let low = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let ordinary = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut root, player.other(), "Goblin Piker", Zone::Battlefield);
    let sweep = put(&mut root, player, "Day of Judgment", Zone::Hand);
    for creature in [high, low, foreign] {
        make_legendary(&mut root, creature);
    }
    root.state.objects[high as usize].growth.power = 3;
    root.state.objects[low as usize].growth.power = -5;
    assert_eq!(root.stats(high).power, 5);
    assert!(root.stats(low).power < 0);
    assert!(!root.object_view(ordinary).is_legendary());

    let mut hexproof = root.clone();
    hexproof.state.players[player.other().index()].hexproof_until_end_turn = true;
    cast(&mut hexproof, sweep, None);
    resolve(&mut hexproof, player.other());
    assert_eq!(hexproof.state.players[player.other().index()].life, 20);

    let original = root.object_ref(high);
    cast(&mut root, sweep, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    assert_eq!(root.state.objects[high as usize].zone, Zone::Graveyard);
    root.move_object(high, Zone::Battlefield);
    assert_ne!(root.object_ref(high), original);
    assert_eq!(root.stats(high).power, 2);
    resolve(&mut root, player.other());
    assert_eq!(root.state.players[player.other().index()].life, 15);
}

const MULTICOLOR_BONUS: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: true,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};
const MULTICOLOR_RETURN: CardRules = CardRules {
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                multicolored: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        },
    ],
    ..MULTICOLOR_BONUS
};
const GREEN_WHITE: u8 = (1 << ChoiceColor::Green.index()) | (1 << ChoiceColor::White.index());

#[test]
fn other_multicolor_creatures_get_a_live_bonus_with_bounded_army_queries() {
    let provider = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(provider, &MULTICOLOR_BONUS)]);
    let player = Player::P0;
    for count in [40, 171] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, provider, Zone::Battlefield);
        game.set_color_effects(&[source], GREEN_WHITE, AnimationDuration::Permanent);
        let mono = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Fleshtaker", Zone::Battlefield);
        let army: Vec<_> = (0..count)
            .map(|_| put(&mut game, player, "Fleshtaker", Zone::Battlefield))
            .collect();

        for attacking in [false, true] {
            if attacking {
                for &card in &army {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(player.other())),
                        blocked: false,
                    });
                }
                game.state.step = Step::Blockers;
            }
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::evaluate_abilities(&game);
                let query = game.characteristic_query();
                for &card in &army {
                    let actual = query.stats(card);
                    assert_eq!((actual.power, actual.toughness), (3, 2));
                }
            })
            .expect("the multicolor anthem has a bounded board query");
        }

        assert_eq!(stats(&game, source), (5, 4));
        assert_eq!(stats(&game, enemy), (2, 2));
        assert_eq!(stats(&game, mono), (2, 2));
        game.set_color_effects(&[mono], GREEN_WHITE, AnimationDuration::Permanent);
        assert_eq!(stats(&game, mono), (3, 2));
        let changed = army[0];
        game.set_color_effects(
            &[changed],
            1 << ChoiceColor::White.index(),
            AnimationDuration::Permanent,
        );
        assert_eq!(stats(&game, changed), (2, 2));
        game.change_controller(game.object_ref(mono), player.other());
        assert_eq!(stats(&game, mono), (2, 2));
        let exact_source = game.object_ref(source);
        game.remove_abilities_exact(
            &[exact_source],
            exact_source,
            player,
            AnimationDuration::EndOfTurn,
        );
        assert_eq!(stats(&game, army[1]), (2, 2));
    }
}

#[test]
fn multicolor_death_uses_departure_colors_and_returns_exact_owned_cards() {
    let provider = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(provider, &MULTICOLOR_RETURN)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, provider, Zone::Battlefield);
        let ours = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let stolen = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        game.change_controller(game.object_ref(stolen), player);
        let stale = put(&mut game, player, "Serra Angel", Zone::Battlefield);
        let mono = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Fleshtaker", Zone::Battlefield);
        game.set_color_effects(
            &[source, ours, stolen, stale],
            GREEN_WHITE,
            AnimationDuration::Permanent,
        );
        let token = game.create_token_batch_capture(
            player,
            Card::from_catalogue_id(5290),
            1,
            false,
            None,
            true,
        )[0]
        .card;
        game.set_color_effects(&[token], GREEN_WHITE, AnimationDuration::Permanent);

        let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
        cast(&mut game, sweep, None);
        resolve(&mut game, opponent);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(ours).colors,
            1 << ChoiceColor::Green.index()
        );
        assert_eq!(game.object_view(stolen).owner, opponent);
        assert_eq!(game.object_view(stale).zone, Zone::Graveyard);
        assert!(!game.on_battlefield(token));
        let original = game.object_ref(stale);
        game.move_object(stale, Zone::Exile);
        game.move_object(stale, Zone::Graveyard);
        assert_ne!(game.object_ref(stale), original);

        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        resolve(&mut game, opponent);
        assert_eq!(game.object_view(ours).zone, Zone::Hand);
        assert_eq!(game.object_view(stolen).zone, Zone::Hand);
        assert_eq!(game.object_view(stolen).owner, opponent);
        for excluded in [source, stale, mono, enemy] {
            assert_eq!(game.object_view(excluded).zone, Zone::Graveyard);
        }
    }
}
