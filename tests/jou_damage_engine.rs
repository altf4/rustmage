//! Rules of combat and prevention supplied by permanents and resolved spells.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn expire(game: &mut Game) {
    let turn = game.state.turn;
    game.state.step = Step::End;
    game.give_priority();
    passes(game);
    assert_ne!(game.state.turn, turn);
}

fn activate(game: &mut Game, card: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(id) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pay(game);
    settle(game);
}

const EVADE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        &[Instruction::GrantSelfAbility(
            SelfGrantedAbilityKind::Intimidate,
        )],
    )],
    ..CardRules::EMPTY
};
const EVADE_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
            SelfGrantedAbilityKind::Intimidate,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_intimidate_uses_live_colors_and_is_removed_by_ability_loss_or_cleanup() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &EVADE), (Card::Shock, &EVADE_TARGET)]);
    for granted_by_spell in [true, false] {
        let p = Player::P1;
        let mut game = scenario(p);
        let attacker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let green = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let red = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
        if granted_by_spell {
            let spell = put(&mut game, p, "Shock", Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(attacker)));
            settle(&mut game);
        } else {
            activate(&mut game, attacker, None);
        }
        let mut expired = game.clone();
        expire(&mut expired);
        assert!(expired.observe(p).self_granted_abilities.is_none());
        attack(&mut game, &[attacker]);
        passes(&mut game);
        assert_eq!(game.state.pending, Pending::Blockers);
        let block = |blocker| Action::Block { attacker, blocker };
        reject(&mut game, block(red));
        act(&mut game.clone(), block(green));
        act(&mut game.clone(), block(artifact));
        game.set_color_effects(&[attacker], colors::RED, AnimationDuration::EndOfTurn);
        reject(&mut game, block(green));
        act(&mut game.clone(), block(red));
        game.remove_abilities_exact(
            &[game.object_ref(attacker)],
            game.object_ref(red),
            p.other(),
            AnimationDuration::EndOfTurn,
        );
        act(&mut game, block(green));
    }
}

#[test]
fn intimidate_and_unrelated_fight_grants_share_one_pass_for_all_block_pairs() {
    const FIGHT: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::FightSource],
        )],
        extras: &CardExtras {
            self_granted_activation_templates: &[0],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &FIGHT)]);
    let p = Player::P0;
    for (grants, width) in [(40usize, 40usize), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(p);
        let red = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let green = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let attackers: Vec<_> = (0..width)
            .map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let fight_time = game.next_role_timestamp();
        for _ in 0..grants {
            let id = put(&mut game, p, "Bear Cub", Zone::Battlefield);
            game.grant_recipient_ability(
                game.object_ref(id),
                Card::Shock,
                SelfGrantedAbilityKind::Activated { ability: 0 },
                fight_time,
                Some(game.state.turn),
            );
        }
        let timestamp = game.next_role_timestamp();
        for &attacker in attackers.iter().step_by(2) {
            game.grant_recipient_ability(
                game.object_ref(attacker),
                Card::Shock,
                SelfGrantedAbilityKind::Intimidate,
                timestamp,
                Some(game.state.turn),
            );
        }
        // A later ability loss suppresses the old grant. Reacquiring the
        // ability after that loss creates a new, effective instance.
        for phase in 0..3 {
            Game::take_static_block_rule_rows();
            Game::take_block_pair_checks();
            Game::limit_next_legality_check(300 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    for (index, &attacker) in attackers.iter().enumerate() {
                        let intimidated = index % 2 == 0 && !(index == 0 && phase == 1);
                        assert_eq!(game.can_block_pair(red, attacker), !intimidated);
                        assert!(game.can_block_pair(green, attacker));
                    }
                });
            })
            .expect("block pairs share one metered grant pass");
            assert_eq!(Game::take_block_pair_checks(), 2 * width);
            assert_eq!(
                Game::take_static_block_rule_rows(),
                game.state.static_sources.len()
                    + grants
                    + width.div_ceil(2)
                    + usize::from(phase == 2)
            );
            let first = game.object_ref(attackers[0]);
            if phase == 0 {
                game.remove_abilities_exact(
                    &[first],
                    game.object_ref(red),
                    p.other(),
                    AnimationDuration::EndOfTurn,
                );
            } else if phase == 1 {
                let later = game.next_role_timestamp();
                game.grant_recipient_ability(
                    first,
                    Card::Shock,
                    SelfGrantedAbilityKind::Intimidate,
                    later,
                    Some(game.state.turn),
                );
            }
        }
    }
}

#[test]
fn stat_and_attack_grants_follow_recipients_without_rescanning_unrelated_fight_grants() {
    const GRANTS: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::CREATURE),
                &[Instruction::FightSource],
            ),
            ActivatedAbility::equip(ManaCost::with_symbols(1, &[])),
        ],
        extras: &CardExtras {
            self_granted_activation_templates: &[0, 1],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GRANTS)]);
    let p = Player::P0;
    for (grants, width) in [(40usize, 40usize), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(p);
        let sword = put(&mut game, p, "Short Sword", Zone::Battlefield);
        put(&mut game, p, "Forest", Zone::Hand);
        let attackers: Vec<_> = (0..width)
            .map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let fight_time = game.next_role_timestamp();
        for _ in 0..grants {
            let id = put(&mut game, p, "Bear Cub", Zone::Battlefield);
            game.grant_recipient_ability(
                game.object_ref(id),
                definition,
                SelfGrantedAbilityKind::Activated { ability: 0 },
                fight_time,
                Some(game.state.turn),
            );
        }
        use SelfGrantedAbilityKind::*;
        for (id, kind) in [
            (
                sword,
                EquipAndBoost {
                    equip: 1,
                    power: 3,
                    toughness: 1,
                },
            ),
            (attackers[0], ControllerHandPower),
            (attackers[1], ControllerArtifactBonus),
            (attackers[2], AttacksEachCombat),
            (attackers[3], CombatDamageAsUnblocked),
        ] {
            let time = game.next_role_timestamp();
            game.grant_recipient_ability(game.object_ref(id), definition, kind, time, None);
        }
        for phase in 0..3 {
            if phase < 2 {
                assert!(
                    game.attach_equipment(
                        game.object_ref(sword),
                        game.object_ref(attackers[phase])
                    )
                );
            } else {
                game.remove_abilities_exact(
                    &[game.object_ref(sword)],
                    game.object_ref(attackers[1]),
                    p,
                    AnimationDuration::EndOfTurn,
                );
            }
            Game::take_recipient_grant_rows();
            Game::limit_next_legality_check(300 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    let query = game.characteristic_query().with_stat_provider_index();
                    for (i, &id) in attackers.iter().enumerate() {
                        let (mut power, mut toughness) = match i {
                            0 => (1, 2),
                            1 => (3, 3),
                            _ => (2, 2),
                        };
                        if i == phase && phase < 2 {
                            power += 3;
                            toughness += 1;
                        }
                        assert_eq!(query.stats(id), Stats { power, toughness });
                        assert_eq!(game.attacks_each_combat(id), i == 2);
                        assert_eq!(game.may_assign_combat_damage_as_unblocked(id), i == 3);
                    }
                });
            })
            .expect("stat and attack checks share one metered grant pass");
            assert_eq!(Game::take_recipient_grant_rows(), grants + 5);
        }
    }
}

const DOUBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::DoubleDamage,
        )],
    }],
    ..CardRules::EMPTY
};

const PROTECT_ATTACKERS: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventDamageToControlledAttackers,
        )],
    }],
    ..CardRules::EMPTY
};

fn hit(game: &mut Game, dealer: CardId, target: Target, combat: bool, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount: 1,
        combat,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn all_damage_doubles_even_if_unpreventable_and_the_recipient_orders_other_changes() {
    let enchantment = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &DOUBLE)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let doubler = spawn(&mut game, q, enchantment, Zone::Battlefield);
    let dealer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 16);
    hit(&mut game, enemy, Target::Card(dealer), true, false);
    hit(&mut game, dealer, Target::Card(enemy), false, true);
    assert_eq!(game.object_view(dealer).damage, 2);
    assert_eq!(game.object_view(enemy).damage, 2);
    let mut stacked = game.clone();
    spawn(&mut stacked, p, enchantment, Zone::Battlefield);
    hit(&mut stacked, dealer, Target::Player(q), true, true);
    choose(&mut stacked, |a| {
        matches!(a, Action::ChooseReplacement { .. })
    });
    assert_eq!(stacked.state.players[q.index()].life, 16);
    let extra = put(
        &mut game,
        p,
        "Torbran, Thane of Red Fell",
        Zone::Battlefield,
    );
    hit(&mut game, dealer, Target::Player(q), true, true);
    assert_eq!(game.actor(), Some(q));
    let saved = game.snapshot();
    let actions = game.legal_actions();
    for (provider, remaining) in [(doubler, 16), (extra, 14)] {
        let index = actions
            .iter()
            .position(
                |a| matches!(a, Action::ChooseReplacement{source,..} if source.card==provider),
            )
            .unwrap();
        let mut child = game.clone();
        child.apply_index(q, game.revision(), index).unwrap();
        act(&mut game, actions[index].clone());
        assert_eq!(game.snapshot(), child.snapshot());
        assert_eq!(game.state.players[q.index()].life, remaining);
        game.restore(&saved).unwrap();
        assert_eq!(game.legal_actions(), actions);
    }
}

#[test]
fn attacking_creatures_including_the_provider_are_protected_only_while_controlled() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECT_ATTACKERS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    attack(&mut game, &[source, attacker]);
    hit(&mut game, enemy, Target::Card(source), true, true);
    hit(&mut game, enemy, Target::Card(attacker), false, true);
    hit(&mut game, enemy, Target::Card(idle), true, true);
    assert_eq!(game.object_view(source).damage, 0);
    assert_eq!(game.object_view(attacker).damage, 0);
    assert_eq!(game.object_view(idle).damage, 1);
    hit(&mut game, enemy, Target::Card(attacker), true, false);
    assert_eq!(game.object_view(attacker).damage, 1);
    game.change_controller(game.object_ref(source), p.other());
    hit(&mut game, enemy, Target::Card(attacker), true, true);
    assert_eq!(game.object_view(attacker).damage, 2);
}

const CONDITIONAL_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentOfKinds(ENCHANTMENT_KIND),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::DOUBLE_STRIKE,
                },
            },
            StaticAbilityFragment::PreventDamageByAttachedUnlessKinds(ENCHANTMENT_KIND),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn conditional_aura_switches_between_damage_prevention_and_double_strike_as_types_change() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &CONDITIONAL_AURA)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let bearer = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    hit(&mut game, bearer, Target::Player(p), false, true);
    hit(&mut game, bearer, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 20);
    hit(&mut game, bearer, Target::Player(p), false, false);
    assert_eq!(game.state.players[p.index()].life, 19);
    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[stripped.object_ref(bearer)],
        stripped.object_ref(aura),
        p,
        AnimationDuration::EndOfTurn,
    );
    hit(&mut stripped, bearer, Target::Player(p), true, true);
    assert_eq!(stripped.state.players[p.index()].life, 19);
    let change = put(&mut game, p, "Jump Scare", Zone::Hand);
    cast(&mut game, change, Some(Target::Card(bearer)));
    settle(&mut game);
    assert!(game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    hit(&mut game, bearer, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 18);
    expire(&mut game);
    assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    hit(&mut game, bearer, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 18);
    game.move_object(aura, Zone::Graveyard);
    hit(&mut game, bearer, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 17);
}

const FORTIFY: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        one(TargetRule::CREATURE),
        &[Instruction::PreventDamageToSourceFromTargetsThisTurn],
    )],
    ..CardRules::EMPTY
};

#[test]
fn prevention_tracks_both_incarnations_for_each_hit_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FORTIFY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let recipient = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let dealer = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let unrelated = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    activate(&mut game, recipient, Some(dealer));
    for viewer in [p, p.other()] {
        let view = game.observe(viewer);
        let shield = &view.creature_damage_shields[0];
        assert_eq!(shield.source, game.object_ref(recipient));
        assert_eq!(
            shield.scope,
            CreatureDamageShieldScope::FromPermanentToSource(game.object_ref(dealer))
        );
    }
    for changed in [dealer, recipient] {
        let mut blink = game.clone();
        blink.move_object(changed, Zone::Exile);
        blink.move_object(changed, Zone::Battlefield);
        hit(&mut blink, dealer, Target::Card(recipient), false, true);
        assert_eq!(blink.object_view(recipient).damage, 1);
    }
    let mut expired = game.clone();
    expire(&mut expired);
    assert!(expired.observe(p).creature_damage_shields.is_empty());
    hit(&mut expired, dealer, Target::Card(recipient), true, true);
    assert_eq!(expired.object_view(recipient).damage, 1);
    game.change_controller(game.object_ref(dealer), p);
    hit(&mut game, dealer, Target::Card(recipient), true, true);
    hit(&mut game, dealer, Target::Card(recipient), false, true);
    assert_eq!(game.object_view(recipient).damage, 0);
    hit(&mut game, dealer, Target::Card(other), false, true);
    assert_eq!(game.object_view(other).damage, 1);
    hit(&mut game, unrelated, Target::Card(recipient), true, true);
    hit(&mut game, dealer, Target::Card(recipient), false, false);
    assert_eq!(game.object_view(recipient).damage, 2);
}
