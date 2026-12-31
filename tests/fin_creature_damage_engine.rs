//! Creature-powered effects use the actual sources and one damage batch.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        &[Instruction::PowerDamage {
            sources: &[0],
            recipients: CreaturePowerDamageRecipients::OtherCreatures,
            factor: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const SELF_HIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Any,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::PowerDamage {
            sources: &[0],
            recipients: CreaturePowerDamageRecipients::TargetGroupAndSelf(1),
            factor: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const BIRD_GROUP: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        program: &[Instruction::PermanentsDealPowerDamage {
            filters: &[BattlefieldFilter {
                subtype: Some("Bird"),
                ..BattlefieldFilter::YOURS
            }],
            exclude_source: true,
        }],
    }],
    ..CardRules::EMPTY
};
const PLUS_ONE_DAMAGE: ReplacementSpec = ReplacementSpec::NoncombatDamageToOpponentPlus(1);
const DAMAGE_BOOSTER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PLUS_ONE_DAMAGE)],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn give_priority(g: &mut Game, player: Player) {
    if g.actor() != Some(player) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(player));
}

fn finish_damage(g: &mut Game, target: Option<Target>) {
    for _ in 0..24 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |action| match action {
            Action::ChooseTarget { target: found } => Some(*found) == target,
            Action::Pass
            | Action::PutTrigger { .. }
            | Action::FinishTargets
            | Action::FinishStackTargets
            | Action::ChooseReplacement { .. }
            | Action::ChooseDamageEvent { .. } => true,
            _ => false,
        });
    }
    panic!("damage batch did not finish");
}

#[test]
fn legal_creature_hits_all_other_creatures_with_its_live_power_and_lifelink() {
    let _scope = fixture_rules::activate(&[(card("Opt"), &SWEEP)]);
    let player = Player::P1;
    let mut g = scenario(player);
    let source = put(&mut g, player, "Healer's Hawk", Zone::Battlefield);
    let ally = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let foe = put(
        &mut g,
        player.other(),
        "Scorpion Sentinel",
        Zone::Battlefield,
    );
    let land = put(&mut g, player.other(), "Forest", Zone::Battlefield);
    let spell = put(&mut g, player, "Opt", Zone::Hand);
    let pump = put(&mut g, player.other(), "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(source)));
    give_priority(&mut g, player.other());
    cast(&mut g, pump, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert_eq!(g.object_view(source).damage, 0);
    assert_eq!(g.state.players[player.index()].life, 28);
}

#[test]
fn self_hit_requires_a_live_source_but_survives_the_other_targets_departure() {
    let _scope = fixture_rules::activate(&[(card("Opt"), &SELF_HIT)]);
    let player = Player::P0;
    for removed_group in [None, Some(0), Some(1)] {
        let mut g = scenario(player);
        let source = put(&mut g, player, "Healer's Hawk", Zone::Battlefield);
        let foe = put(&mut g, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, player, "Opt", Zone::Hand);
        let bounce = put(&mut g, player.other(), "Unsummon", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        let choose_source = Action::ChooseTarget {
            target: Target::Card(source),
        };
        act(&mut g, choose_source.clone());
        reject(&mut g, choose_source);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(foe),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        if let Some(group) = removed_group {
            let object = if group == 0 { source } else { foe };
            give_priority(&mut g, player.other());
            cast(&mut g, bounce, Some(Target::Card(object)));
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(g.object_view(object).zone, Zone::Hand);
            let bounced = g.object_ref(object);
            g.move_object(object, Zone::Battlefield);
            assert_ne!(g.object_ref(object), bounced);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(source).zone,
            if removed_group == Some(0) {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            },
        );
        assert_eq!(
            g.object_view(foe).damage,
            i128::from(removed_group.is_none())
        );
        assert_eq!(
            g.state.players[player.index()].life,
            20 + match removed_group {
                None => 2,
                Some(0) => 0,
                Some(1) => 1,
                _ => unreachable!(),
            },
        );
    }
}

#[test]
fn matching_other_permanents_use_their_own_power_and_damage_abilities() {
    let _scope = fixture_rules::activate(&[(card("Sazh's Chocobo"), &BIRD_GROUP)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let source = put(&mut g, player, "Sazh's Chocobo", Zone::Hand);
    put(&mut g, player, "Sazh's Chocobo", Zone::Battlefield);
    put(&mut g, player, "Healer's Hawk", Zone::Battlefield);
    put(&mut g, player, "Bear Cub", Zone::Battlefield);
    put(&mut g, player.other(), "Healer's Hawk", Zone::Battlefield);
    let foe = put(
        &mut g,
        player.other(),
        "Scorpion Sentinel",
        Zone::Battlefield,
    );
    g.state.objects[foe as usize].growth.toughness = 3;
    cast(&mut g, source, None);
    finish_damage(&mut g, Some(Target::Card(foe)));
    assert_eq!(g.object_view(foe).damage, 5);
    assert_eq!(g.state.players[player.index()].life, 21);
    assert_eq!(g.state.players[player.other().index()].life, 20);
}

#[test]
fn damage_batch_replacement_choices_branch_and_restore_with_actual_source() {
    let _scope =
        fixture_rules::activate(&[(card("Opt"), &SWEEP), (card("Short Bow"), &DAMAGE_BOOSTER)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    let source = put(&mut parent, player, "Healer's Hawk", Zone::Battlefield);
    let plus = put(&mut parent, player, "Short Bow", Zone::Battlefield);
    let double = put(&mut parent, player, "Twinflame Tyrant", Zone::Battlefield);
    let foe = put(
        &mut parent,
        player.other(),
        "Scorpion Sentinel",
        Zone::Battlefield,
    );
    parent.state.objects[foe as usize].growth.toughness = 3;
    let spell = put(&mut parent, player, "Opt", Zone::Hand);
    cast(&mut parent, spell, Some(Target::Card(source)));
    act(&mut parent, Action::Pass);
    act(&mut parent, Action::Pass);
    assert_eq!(parent.actor(), Some(player.other()));
    let pending_damage = parent
        .observe(player.other())
        .replacement_choice
        .unwrap()
        .damage
        .unwrap();
    assert_eq!(pending_damage.source.reference, parent.object_ref(source));
    assert_eq!(pending_damage.target, Target::Card(foe));
    assert_eq!(pending_damage.amount, 1);
    let plus_first = Action::ChooseReplacement {
        source: parent.object_ref(plus),
        ability: 0,
    };
    let double_first = Action::ChooseReplacement {
        source: parent.object_ref(double),
        ability: 0,
    };
    let actions = parent.legal_actions();
    let index = actions.iter().position(|a| *a == double_first).unwrap();
    assert!(actions.contains(&plus_first));
    let revision = parent.revision();
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut sibling = parent;
    assert_eq!(
        raw.apply(player, double_first.clone()),
        Err(Error::WrongActor),
    );
    assert_eq!(raw.snapshot(), saved);
    act(&mut raw, double_first);
    indexed
        .apply_index(player.other(), revision, index)
        .unwrap();
    act(&mut sibling, plus_first.clone());
    for game in [&mut raw, &mut indexed, &mut sibling] {
        finish_damage(game, None);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(foe).damage, 3);
    assert_eq!(sibling.object_view(foe).damage, 4);
    assert_eq!(raw.object_view(double).damage, 1);
    assert_eq!(raw.state.players[player.index()].life, 24);
    assert_eq!(sibling.state.players[player.index()].life, 25);
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player.other(), revision, index),
        Err(Error::StaleRevision),
    );
    act(&mut indexed, plus_first);
    finish_damage(&mut indexed, None);
    assert_eq!(indexed.snapshot(), sibling.snapshot());
}

#[test]
fn creature_group_uses_separate_live_sources_against_a_planeswalker_or_battle() {
    const GROUP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec {
                    rule: TargetRule::YOUR_CREATURE,
                    min: 1,
                    max: 2,
                },
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::Any,
                    predicate: &TargetPredicate::Kinds(64),
                }),
            ]),
            &[
                Instruction::SelectGroup(0),
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::power_damage(&[0], 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    const BATTLE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec {
                    rule: TargetRule::YOUR_CREATURE,
                    min: 1,
                    max: 2,
                },
                TargetSpec::one(TargetRule::permanent(BATTLE_KIND, TargetRelation::Any)),
            ]),
            match GROUP.effect {
                Effect::Spell(_, program) => program,
                _ => panic!("missing group damage program"),
            },
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(card("Opt"), &GROUP), (card("Divination"), &BATTLE)]);
    let player = Player::P0;

    for (spell_name, recipient_name, counter) in [
        ("Opt", "Ajani, Caller of the Pride", CounterKind::Loyalty),
        ("Divination", "@fixture/siege-front", CounterKind::Defense),
    ] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, spell_name, Zone::Hand);
        let hawk = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let recipient = put(&mut game, player.other(), recipient_name, Zone::Battlefield);
        game.add_counter(recipient, counter, 10);
        if counter == CounterKind::Defense {
            let object = game.object_ref(recipient);
            game.set_battle_protector(object, player);
        }
        announce(
            &mut game,
            spell,
            &[
                Target::Card(hawk),
                Target::Card(giant),
                Target::Card(recipient),
            ],
        );
        let mut vanished = game.clone();
        vanished.move_object(hawk, Zone::Graveyard);
        settle(&mut vanished);
        assert_eq!(vanished.counter_count(recipient, counter), 6);
        assert_eq!(vanished.state.players[player.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.counter_count(recipient, counter), 4);
        assert_eq!(game.state.players[player.index()].life, 22);
    }
}

#[test]
fn disjoint_target_groups_reject_an_incomplete_spell_and_dead_end_first_choice() {
    const DISJOINT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec {
                    rule: TargetRule::Grouped {
                        base: &TargetRule::Filtered {
                            base: &TargetRule::CREATURE,
                            predicate: &TargetPredicate::Subtype("Bear"),
                        },
                        constraint: TargetGroupConstraint::OtherThanGroup(0),
                    },
                    min: 2,
                    max: 2,
                },
            ]),
            &[Instruction::DamageByGroup { first: 0, other: 1 }],
        ),
        ..CardRules::EMPTY
    };

    let _rules = fixture_rules::activate(&[(card("Opt"), &DISJOINT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let announce = Action::AnnounceCast { card: spell };
        reject(&mut game, announce.clone());

        let witness = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        act(&mut game, announce);
        let target = |card| Action::ChooseTarget {
            target: Target::Card(card),
        };
        reject(&mut game, target(first));
        // A spare creature is legal, but neither of the only two Bears is.
        let mut wide = game.clone();
        for _ in 0..96 {
            put(&mut wide, player, "Hill Giant", Zone::Battlefield);
        }
        Game::take_target_walks();
        let choices = wide.legal_actions();
        let walks = Game::take_target_walks();
        assert_eq!(choices.len(), 98);
        assert!(!choices.contains(&target(first)));
        assert!(walks <= 3, "disjoint groups took {walks} target walks");
        act(&mut game, target(witness));
        act(&mut game, target(first));
        reject(&mut game, target(first));
        act(&mut game, target(second));
        pay(&mut game);
        settle(&mut game);
        for target in [first, second] {
            assert_eq!(game.object_view(target).damage, 1);
        }
        assert_eq!(game.object_view(witness).damage, 0);
    }
}

#[test]
fn disjoint_target_groups_can_use_players_without_permanents() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Boulder Dash", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Player(player.other()), Target::Player(player)],
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 19);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn a_creature_sweeps_other_creatures_and_opponents_with_one_lifelink_gain() {
    const SWEEP_AND_OPPONENTS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
            &[Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::OtherCreaturesAndOpponents,
                factor: 1,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(card("Opt"), &SWEEP_AND_OPPONENTS)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    let dealer = put(&mut game, caster, "Healer's Hawk", Zone::Battlefield);
    let ally = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Elspeth, Storm Slayer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let spell = put(&mut game, caster, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(dealer)));
    let pump = put(&mut game, opponent, "Giant Growth", Zone::Hand);
    give_priority(&mut game, opponent);
    cast(&mut game, pump, Some(Target::Card(dealer)));
    settle(&mut game);
    assert_eq!(game.object_view(dealer).damage, 0);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 6);
    assert_eq!(game.state.players[opponent.index()].life, 16);
    assert_eq!(game.state.players[caster.index()].life, 32);
    assert_eq!(
        game.state.players[caster.index()].life_gain_events_this_turn,
        1
    );
}
