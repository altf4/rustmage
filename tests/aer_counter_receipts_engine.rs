use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PLAYER_PLUS: ReplacementSpec = ReplacementSpec::AdditionalPlayerCounterOfEachKind;
const PERMANENT_PLUS: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::PermanentWithAnyKinds(1 | 16),
    kind: None,
    factor: 1,
    add: 1,
    effects_only: false,
};
const CONSTRICTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PERMANENT_PLUS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, PLAYER_PLUS)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[PERMANENT_PLUS, PLAYER_PLUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SKYSHIP: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
        ]))),
        program: &[Instruction::AddOneOfEachCounterKind],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack_trigger(game: &mut Game, ship: CardId) {
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    act(game, Action::Attack { card: ship });
    act(game, Action::FinishAttackers);
    for _ in 0..14 {
        let actions = game.legal_actions();
        if actions
            .iter()
            .any(|action| matches!(action, Action::ChooseTarget { .. }))
        {
            return;
        }
        if let Some(action) = actions
            .into_iter()
            .find(|action| matches!(action, Action::FinishBlockers | Action::PutTrigger { .. }))
        {
            act(game, action);
        } else {
            act(game, Action::Pass);
        }
    }
    panic!("combat damage did not create an announced target choice");
}

#[test]
fn simultaneous_counter_kinds_share_one_affected_recipient_replacement_order() {
    let snake = Card::from_name("Grizzly Bears").unwrap();
    let ship = Card::from_name("Healer's Hawk").unwrap();
    let _rules = fixture_rules::activate(&[(snake, &CONSTRICTOR), (ship, &SKYSHIP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let snake = spawn(&mut game, player, snake, Zone::Battlefield);
    let ship = spawn(&mut game, player, ship, Zone::Battlefield);
    let vorinclex = put(
        &mut game,
        player,
        "Vorinclex, Monstrous Raider",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    game.state.players[player.index()].add_player_counter(PlayerCounterKind::Energy, 1);
    game.state.players[player.index()].add_player_counter(PlayerCounterKind::Experience, 1);
    game.add_counter(artifact, CounterKind::PlusOne, 1);
    game.add_counter(artifact, CounterKind::Charge, 1);
    let snake = game.object_ref(snake);
    let vorinclex = game.object_ref(vorinclex);
    attack_trigger(&mut game, ship);

    for (target, winding_slot) in [(Target::Card(artifact), 0), (Target::Player(player), 1)] {
        let mut ready = game.clone();
        act(&mut ready, Action::ChooseTarget { target });
        if ready.legal_actions().contains(&Action::FinishTargets) {
            act(&mut ready, Action::FinishTargets);
        }
        pass_pair(&mut ready);
        assert_eq!(ready.actor(), Some(player));
        for (source, ability, expected) in [(snake, winding_slot, 5), (vorinclex, 0, 4)] {
            let mut branch = ready.clone();
            act(&mut branch, Action::ChooseReplacement { source, ability });
            assert_eq!(
                branch.state.pending,
                Pending::Priority,
                "choosing the replacement order once settles both kinds for {target:?}"
            );
            if matches!(target, Target::Player(_)) {
                let affected = &branch.state.players[player.index()];
                assert_eq!(
                    affected.player_counter(PlayerCounterKind::Experience),
                    expected
                );
                assert_eq!(affected.player_counter(PlayerCounterKind::Energy), expected);
                assert_eq!(affected.player_counter(PlayerCounterKind::Poison), 0);
            } else {
                assert_eq!(
                    branch.counter_count(artifact, CounterKind::PlusOne),
                    expected
                );
                assert_eq!(
                    branch.counter_count(artifact, CounterKind::Charge),
                    expected
                );
                assert_eq!(branch.counter_count(artifact, CounterKind::Shield), 0);
            }
        }
    }
}

#[test]
fn extra_player_counters_follow_the_recipient_instead_of_the_placer() {
    const COUNTERS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::PutPlayerCountersScaled {
                    players: PlayerSet::Opponent,
                    kind: PlayerCounterKind::Energy,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::PutPlayerCountersScaled {
                    players: PlayerSet::Controller,
                    kind: PlayerCounterKind::Experience,
                    amount: AmountValue::Fixed(1),
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let snake = Card::from_name("Grizzly Bears").unwrap();
    let producer = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(snake, &CONSTRICTOR), (producer, &COUNTERS)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        for _ in 0..2 {
            spawn(&mut game, caster.other(), snake, Zone::Battlefield);
        }
        let spell = spawn(&mut game, caster, producer, Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(caster.other()));
        choose(&mut game, |action| {
            matches!(action, Action::ChooseReplacement { .. })
        });
        settle(&mut game);
        assert_eq!(
            game.state.players[caster.other().index()].player_counter(PlayerCounterKind::Energy),
            3
        );
        assert_eq!(
            game.state.players[caster.index()].player_counter(PlayerCounterKind::Experience),
            1
        );
        assert_eq!(
            game.state.players[caster.other().index()].player_counter(PlayerCounterKind::Poison),
            0
        );
    }
}
