//! Wither damage remains a damage event while counter replacements suspend it.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BODY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::WITHER.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
const TANK: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    ..CardRules::EMPTY
};
const CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const DEATH: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec::one(CREATURE)),
        program: &[Instruction::Damage(1)],
    }],
    ..BODY
};
const KILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(CREATURE)),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
const BARRIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    extras: &CardExtras::EMPTY,
    ..CardRules::EMPTY
};
fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn ready(g: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if condition(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseReplacement { .. }
            )
        });
    }
    panic!("bounded wither continuation");
}
fn drain(g: &mut Game) {
    ready(g, |g| {
        g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending_triggers.is_empty()
    });
}
fn bite(g: &mut Game, p: Player, source: CardId, target: CardId) {
    let spell = put(g, p, "Bite Down", Zone::Hand);
    announce(g, spell, &[Target::Card(source), Target::Card(target)]);
}
#[test]
fn wither_noncombat_counter_replacements_do_not_multiply_lifelink() {
    let _scope =
        fixture_rules::activate(&[(card("Bear Cub"), &BODY), (card("Gigantosaurus"), &TANK)]);
    for p in [Player::P0, Player::P1] {
        for doubled in [false, true] {
            let mut g = scenario(p);
            let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            g.state.objects[source as usize].owner = p.other();
            let foe = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
            if doubled {
                put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
            }
            bite(&mut g, p, source, foe);
            drain(&mut g);
            assert_eq!(
                g.counter_count(foe, CounterKind::MinusOne),
                if doubled { 6 } else { 3 }
            );
            assert_eq!(g.object_view(foe).damage, 0);
            assert!(g.state.objects[foe as usize].damaged_this_turn);
            assert_eq!(g.state.players[p.index()].life, 23);
            assert_eq!(g.state.players[p.other().index()].life, 20);
        }
    }
}
#[test]
fn wither_combat_counters_are_not_effects_and_retaliation_is_simultaneous() {
    let _scope =
        fixture_rules::activate(&[(card("Bear Cub"), &BODY), (card("Gigantosaurus"), &TANK)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
        put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
        g.state.attackers.push(Attacker {
            card: source,
            defender: Some(CombatDefender::Player(p.other())),
            blocked: true,
        });
        g.state.blocks.push((foe, source));
        g.state.blocking.push(foe);
        g.state.step = Step::Blockers;
        g.give_priority();
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.counter_count(foe, CounterKind::MinusOne), 3);
        assert_eq!(g.object_view(foe).damage, 0);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].life, 23);
    }
}
#[test]
fn wither_prevention_and_counter_prohibition_have_different_damage_results() {
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &BODY),
        (card("Gigantosaurus"), &TANK),
        (card("Short Bow"), &BARRIER),
    ]);
    for shield in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
        if shield {
            g.add_counter(foe, CounterKind::Shield, 1);
        } else {
            put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
        }
        bite(&mut g, p, source, foe);
        drain(&mut g);
        assert_eq!(g.counter_count(foe, CounterKind::MinusOne), 0);
        assert_eq!(g.object_view(foe).damage, 0);
        assert_eq!(g.state.objects[foe as usize].damaged_this_turn, !shield);
        assert_eq!(
            g.state.players[p.index()].life,
            if shield { 20 } else { 23 }
        );
    }
}
#[test]
fn wither_zero_toughness_and_deathtouch_kill_without_marked_damage() {
    const TOUCH: CardRules = CardRules {
        keywords: BODY.keywords.union(Keywords::DEATHTOUCH),
        ..BODY
    };
    const IMMORTAL: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        keywords: Keywords::INDESTRUCTIBLE,
        ..TANK
    };
    for (source_rules, target_rules) in [(&BODY, &IMMORTAL), (&TOUCH, &TANK)] {
        let _scope = fixture_rules::activate(&[
            (card("Bear Cub"), source_rules),
            (card("Gigantosaurus"), target_rules),
        ]);
        let mut g = scenario(Player::P0);
        let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, Player::P1, "Gigantosaurus", Zone::Battlefield);
        bite(&mut g, Player::P0, source, foe);
        drain(&mut g);
        assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].life, 23);
    }
}
#[test]
fn wither_counter_replacement_completion_is_owned_across_raw_index_restore() {
    let _scope =
        fixture_rules::activate(&[(card("Bear Cub"), &BODY), (card("Gigantosaurus"), &TANK)]);
    let mut parent = scenario(Player::P0);
    let source = put(&mut parent, Player::P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut parent, Player::P1, "Gigantosaurus", Zone::Battlefield);
    parent.state.objects[foe as usize].growth.toughness = 20;
    for _ in 0..2 {
        put(
            &mut parent,
            Player::P1,
            "Doubling Season",
            Zone::Battlefield,
        );
    }
    bite(&mut parent, Player::P0, source, foe);
    ready(&mut parent, |g| {
        matches!(g.state.pending, Pending::Replacement { .. })
    });
    assert_eq!(parent.counter_count(foe, CounterKind::MinusOne), 0);
    assert_eq!(parent.state.players[0].life, 20);
    let action = parent
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseReplacement { .. }))
        .unwrap();
    let index = parent
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let revision = parent.revision();
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut sibling = parent.clone();
    drop(parent);
    assert_eq!(
        raw.apply(Player::P0, action.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), saved);
    raw.apply(Player::P1, action.clone()).unwrap();
    indexed.apply_index(Player::P1, revision, index).unwrap();
    drain(&mut raw);
    drain(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(sibling.counter_count(foe, CounterKind::MinusOne), 0);
    assert_eq!(raw.counter_count(foe, CounterKind::MinusOne), 12);
    assert_eq!(raw.state.players[0].life, 23);
    sibling.restore(&saved).unwrap();
    assert_eq!(
        sibling.apply_index(Player::P1, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut sibling, action);
    drain(&mut sibling);
    assert_eq!(raw.snapshot(), sibling.snapshot());
}
#[test]
fn wither_uses_departed_sources_last_known_keywords() {
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &DEATH),
        (card("Gigantosaurus"), &TANK),
        (card("Shock"), &KILL),
    ]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Player::P1, "Gigantosaurus", Zone::Battlefield);
    let kill = put(&mut g, Player::P0, "Shock", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(source)));
    ready(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    drain(&mut g);
    assert_eq!(g.counter_count(foe, CounterKind::MinusOne), 1);
    assert_eq!(g.object_view(foe).damage, 0);
    assert_eq!(g.state.players[0].life, 21);
}

const TOXIC_BODY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNTER_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CountersPlacedOnRecipientByYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::CounterPlacementAmount,
        )],
    }],
    ..CardRules::EMPTY
};

fn toxic_attacks(game: &mut Game, attackers: &[CardId]) {
    ready(game, |game| game.state.pending == Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    ready(game, |game| game.state.pending == Pending::Blockers);
    act(game, Action::FinishBlockers);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const fn toxic_replacement(factor: u32, add: u32) -> ReplacementSpec {
    ReplacementSpec::PlayerCounters {
        kind: PlayerCounterKind::Poison,
        relation: CastRelation::You,
        placed_by: Some(CastRelation::Opponent),
        effects_only: false,
        factor,
        add,
    }
}

#[test]
fn toxic_aggregates_a_recipient_and_restores_before_replacement_order() {
    const ADD: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                toxic_replacement(1, 1),
            )],
        }],
        extras: &CardExtras {
            replacement_effects: &[toxic_replacement(1, 1)],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const DOUBLE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                toxic_replacement(2, 0),
            )],
        }],
        extras: &CardExtras {
            replacement_effects: &[toxic_replacement(2, 0)],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &TOXIC_BODY),
        (card("Hedron Archive"), &COUNTER_OBSERVER),
        (card("Short Bow"), &ADD),
        (card("Doubling Season"), &DOUBLE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut parent = scenario(player);
        let first = put(&mut parent, player, "Bear Cub", Zone::Battlefield);
        let second = put(&mut parent, player, "Bear Cub", Zone::Battlefield);
        put(&mut parent, player, "Hedron Archive", Zone::Battlefield);
        put(&mut parent, opponent, "Hedron Archive", Zone::Battlefield);
        let add = put(&mut parent, opponent, "Short Bow", Zone::Battlefield);
        let double = put(&mut parent, opponent, "Doubling Season", Zone::Battlefield);
        toxic_attacks(&mut parent, &[first, second]);
        assert_eq!(
            parent.state.pending,
            Pending::Replacement { player: opponent }
        );
        assert_eq!(
            parent.state.players[opponent.index()].player_counter(PlayerCounterKind::Poison),
            0
        );
        assert_eq!(parent.state.players[player.index()].life, 20);
        assert_eq!(parent.state.players[opponent.index()].life, 20);

        let add_first = Action::ChooseReplacement {
            source: parent.object_ref(add),
            ability: 0,
        };
        let double_first = Action::ChooseReplacement {
            source: parent.object_ref(double),
            ability: 0,
        };
        let add_index = parent
            .legal_actions()
            .iter()
            .position(|action| *action == add_first)
            .unwrap();
        let revision = parent.revision();
        let saved = parent.snapshot();
        let mut raw = parent.clone();
        let mut indexed = parent.clone();
        let mut restored = parent.clone();
        let mut other_order = parent.clone();
        drop(parent);

        assert_eq!(raw.apply(player, add_first.clone()), Err(Error::WrongActor));
        assert_eq!(raw.snapshot(), saved);
        raw.apply(opponent, add_first.clone()).unwrap();
        indexed.apply_index(opponent, revision, add_index).unwrap();
        restored.restore(&saved).unwrap();
        assert_eq!(
            restored.apply_index(opponent, revision, add_index),
            Err(Error::StaleRevision)
        );
        restored.apply(opponent, add_first).unwrap();
        other_order.apply(opponent, double_first).unwrap();

        let source = raw
            .state
            .stack
            .iter()
            .find_map(|packet| packet.counter_placement.as_deref())
            .or_else(|| {
                raw.state
                    .pending_triggers
                    .iter()
                    .find_map(|packet| packet.counter_placement.as_deref())
            })
            .expect("one post-replacement placement receipt");
        assert_eq!(source.recipient, CounterRecipient::Player(opponent));
        assert_eq!(source.placed_by, player);
        assert_eq!(source.amount, 6);

        for (branch, amount) in [
            (&mut raw, 6),
            (&mut indexed, 6),
            (&mut restored, 6),
            (&mut other_order, 5),
        ] {
            drain(branch);
            assert_eq!(
                branch.state.players[opponent.index()].player_counter(PlayerCounterKind::Poison),
                amount
            );
            assert_eq!(branch.state.players[opponent.index()].life, 14);
            assert_eq!(
                branch.state.players[player.index()].life,
                26 + i128::from(amount)
            );
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.snapshot(), restored.snapshot());
    }
}

#[test]
fn toxic_adds_temporary_and_attached_instances_in_ability_timestamp_order() {
    const AURA: AuraSpec = AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    };
    const TOXIC_AURA: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(CREATURE))),
        aura: Some(AURA),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentToxic(2)],
        }],
        ..CardRules::EMPTY
    };
    const REMOVE: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(CREATURE))),
        aura: Some(AURA),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::RemoveAttachedAbilities],
        }],
        ..CardRules::EMPTY
    };
    const TEMPORARY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(CREATURE)),
            &[Instruction::GrantToxic {
                subject: Subject::Targets,
                amount: 3,
                duration: AnimationDuration::EndOfTurn,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &TOXIC_BODY),
        (card("Pacifism"), &TOXIC_AURA),
        (card("Petrify"), &REMOVE),
        (card("Giant Growth"), &TEMPORARY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let attached = put(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, attached, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(game.object_view(attacker).toxic, 3);

    let blanking = put(&mut game, player, "Petrify", Zone::Hand);
    cast(&mut game, blanking, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(game.object_view(attacker).toxic, 0);

    let spell = put(&mut game, player, "Giant Growth", Zone::Hand);
    announce(&mut game, spell, &[Target::Card(attacker)]);
    drain(&mut game);
    assert_eq!(game.object_view(attacker).toxic, 3);
    toxic_attacks(&mut game, &[attacker]);
    assert_eq!(game.state.players[0].life, 20);
    assert_eq!(game.state.players[1].life, 17);
    assert_eq!(
        game.state.players[1].player_counter(PlayerCounterKind::Poison),
        3
    );
}

#[test]
fn toxic_ignores_prevented_combat_damage_and_noncombat_player_damage() {
    const PROTECTION: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayerProtectionFromOpponents],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &TOXIC_BODY),
        (card("Short Bow"), &PROTECTION),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = game.damage_source(attacker);
    game.apply_damage_batch(&[DamageEvent {
        source,
        preventable: true,
        target: Target::Player(opponent),
        amount: 1,
        combat: false,
    }]);
    assert_eq!(
        game.state.players[opponent.index()].player_counter(PlayerCounterKind::Poison),
        0
    );
    assert_eq!(game.state.players[opponent.index()].life, 19);
    put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    toxic_attacks(&mut game, &[attacker]);
    assert_eq!(
        game.state.players[opponent.index()].player_counter(PlayerCounterKind::Poison),
        0
    );
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn toxic_counter_observer_combines_mixed_entry_and_proliferate_amounts_per_recipient() {
    const ENTERS: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            fixed_entry_counters: &[(CounterKind::PlusOne, 2), (CounterKind::Shield, 1)],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const PROLIFERATE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::Proliferate(AmountValue::Fixed(1))],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Hedron Archive"), &COUNTER_OBSERVER),
        (card("Bear Cub"), &ENTERS),
        (card("Giant Growth"), &PROLIFERATE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hedron Archive", Zone::Battlefield);
    let entrant = put(&mut game, player, "Bear Cub", Zone::Hand);
    announce(&mut game, entrant, &[]);
    drain(&mut game);
    assert_eq!(game.state.players[0].life, 23);
    assert_eq!(game.counter_count(entrant, CounterKind::Shield), 1);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 2);

    game.state.players[opponent.index()].poison_counters = 1;
    let spell = put(&mut game, player, "Giant Growth", Zone::Hand);
    announce(&mut game, spell, &[]);
    ready(&mut game, |game| {
        matches!(game.state.pending, Pending::Proliferate { .. })
    });
    let object = game.object_ref(entrant);
    act(&mut game, Action::ProliferatePermanent { object });
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    drain(&mut game);
    assert_eq!(game.state.players[0].life, 26);
    assert_eq!(game.counter_count(entrant, CounterKind::Shield), 2);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 3);
    assert_eq!(
        game.state.players[1].player_counter(PlayerCounterKind::Poison),
        2
    );
}
