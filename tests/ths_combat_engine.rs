//! Turn-wide requirements and live combat restrictions.
use crate::{forks::branch, support::*};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const MORE_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(game) {
            return;
        }
        match &game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            other => panic!("unexpected combat decision {other:?}"),
        }
    }
    panic!("combat checkpoint not reached");
}

fn schedule(game: &mut Game) {
    let spell = put(game, P, "Divination", Zone::Hand);
    cast(game, spell, None);
    settle(game);
}

#[test]
fn attack_this_turn_is_satisfied_by_an_earlier_declaration_but_not_by_another_creature() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &MORE_COMBAT)]);
    for late in [false, true] {
        let mut g = scenario(P);
        let angel = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        let threats = put(&mut g, Q, "Imaginary Threats", Zone::Hand);
        schedule(&mut g);
        let require = |game: &mut Game| {
            act(game, Action::Pass);
            game.state.players[Q.index()].mana = [0, 2, 0, 0, 0, 2];
            cast(game, threats, Some(Target::Player(P)));
            settle(game);
        };
        if !late {
            require(&mut g);
        }
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        if !late {
            reject(&mut g, Action::FinishAttackers);
        }
        act(&mut g, Action::Attack { card: angel });
        act(&mut g, Action::FinishAttackers);
        reach(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::FinishBlockers);
        reach(&mut g, |g| g.state.step == Step::EndCombat);
        if late {
            require(&mut g);
        }
        let new = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
        g.state.objects[new as usize].summoning_sick = true;
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        assert!(!g.object_view(angel).tapped);
        reject(&mut g, Action::FinishAttackers);
        act(&mut g, Action::Attack { card: new });
        branch(&mut g, Action::FinishAttackers);
        assert_eq!(g.state.attackers.len(), 1);
        assert_eq!(g.state.attackers[0].card, new);
    }
}

fn walker(g: &mut Game) -> ObjectRef {
    let id = put(g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, 8);
    g.object_ref(id)
}

#[test]
fn attack_this_turn_allows_a_free_walker_route_and_keeps_each_combat_requirements() {
    const REQUIRE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RequirePlayersAttacksThisTurn(
                PlayerSet::Opponent,
            )],
        ),
        ..CardRules::EMPTY
    };
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackControllerTax {
                amount: 2,
                condition: StatValue::Fixed(1),
            }],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &MORE_COMBAT),
        (Card::from_name("Lightning Strike").unwrap(), &REQUIRE),
        (Card::from_name("Glorious Anthem").unwrap(), &TAX),
    ]);
    let mut g = scenario(P);
    let raptor = put(&mut g, P, "Relentless Raptor", Zone::Battlefield);
    let angel = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let tax = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let spell = put(&mut g, Q, "Lightning Strike", Zone::Hand);
    schedule(&mut g);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    settle(&mut g);
    let mut taxed = g.clone();
    reach(&mut taxed, |g| g.state.pending == Pending::Attackers);
    branch(&mut taxed, Action::FinishAttackers);

    let defender = walker(&mut g);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    for card in [raptor, angel] {
        act(&mut g, Action::AttackPlaneswalker { card, defender });
    }
    branch(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    reach(&mut g, |g| g.state.step == Step::EndCombat);
    g.move_object(tax, Zone::Graveyard);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: raptor });
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn checking_turn_requirements_indexes_exact_attackers_once_per_visit() {
    for count in [40, 171] {
        let mut g = scenario(P);
        let bodies: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, "Serra Angel", Zone::Battlefield))
            .collect();
        g.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_attack_until_cleanup = [1, 0];
        for &id in &bodies {
            let reference = g.object_ref(id);
            g.state.attacked_this_turn.push(reference);
        }
        g.move_object(bodies[0], Zone::Exile);
        g.move_object(bodies[0], Zone::Battlefield);
        Game::limit_next_legality_check(32 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &id in &bodies {
                    assert_eq!(g.attacks_each_combat(id), id == bodies[0]);
                }
            })
        })
        .expect("the attack history is shared across the visit");
    }
}

const ISLAND_REQUIRED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttackRequiresDefenderLandType(BasicLandType::Island),
            StaticAbilityFragment::AttacksEachCombat,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn defender_land_type_is_live_for_players_walkers_battles_and_requirements() {
    const ADD_TYPE: CardRules = CardRules {
        effect: Effect::Spell(
            rustmage_core::cards::authored::one(TargetRule::LAND),
            &[Instruction::AddBasicLandType {
                subject: Subject::Targets,
                kind: BasicLandType::Island,
            }],
        ),
        ..CardRules::EMPTY
    };
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(bear, &ISLAND_REQUIRED), (Card::Divination, &ADD_TYPE)]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, bear, Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    put(&mut g, P, "Island", Zone::Battlefield);
    put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let planeswalker = walker(&mut g);
    let siege = put(&mut g, P, "@fixture/siege-front", Zone::Battlefield);
    g.add_counter(siege, CounterKind::Defense, 6);
    let battle = g.object_ref(siege);
    g.set_battle_protector(battle, Q);
    let options = [
        Action::Attack { card },
        Action::AttackPlaneswalker {
            card,
            defender: planeswalker,
        },
        Action::AttackBattle {
            card,
            defender: battle,
        },
    ];
    let mut blocked = g.clone();
    reach(&mut blocked, |g| g.state.pending == Pending::Attackers);
    for action in &options {
        reject(&mut blocked, action.clone());
    }
    let mut blank = blocked.clone();
    let object = blank.object_ref(card);
    blank.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
    act(&mut blank, Action::Attack { card });
    act(&mut blocked, Action::FinishAttackers);

    let spell = put(&mut g, P, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(land)));
    settle(&mut g);
    assert!(g.has_subtype(land, "Forest") && g.has_subtype(land, "Island"));
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    let mut lost = g.clone();
    lost.move_object(land, Zone::Exile);
    lost.move_object(land, Zone::Battlefield);
    reject(&mut lost, Action::Attack { card });
    for action in options {
        let mut choice = g.clone();
        branch(&mut choice, action);
        branch(&mut choice, Action::FinishAttackers);
        choice.move_object(land, Zone::Exile);
        assert_eq!(choice.state.attackers[0].card, card);
    }
}

#[test]
fn land_witness_is_shared_even_when_no_required_attack_is_possible() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &ISLAND_REQUIRED)]);
    for (lands, bodies) in [(40, 40), (40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(P);
        let ids: Vec<_> = (0..bodies)
            .map(|_| spawn(&mut g, P, bear, Zone::Battlefield))
            .collect();
        for _ in 0..lands {
            put(&mut g, Q, "Forest", Zone::Battlefield);
        }
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        for qualified in [false, true] {
            if qualified {
                put(&mut g, Q, "Island", Zone::Battlefield);
            }
            Game::limit_next_legality_check(220 * g.state.objects.len());
            g.check_work(|| {
                ability_evaluation::during_visit(&g, || {
                    for &card in &ids {
                        assert_eq!(g.can_declare_attacker(P, card), qualified);
                    }
                })
            })
            .expect("each opposing land is checked once per attack query");
        }
    }
}

#[test]
fn only_current_extra_turns_forbid_declaration_even_for_a_required_attacker() {
    const LIMITED: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CannotAttackDuringExtraTurns,
                StaticAbilityFragment::AttacksEachCombat,
            ],
        }],
        ..CardRules::EMPTY
    };
    const SKIP: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SkipExtraTurns],
        }],
        ..CardRules::EMPTY
    };
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::BlinkAttacking],
        ),
        ..CardRules::EMPTY
    };
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (bear, &LIMITED),
        (Card::Divination, &MORE_COMBAT),
        (Card::GrizzlyBears, &SKIP),
        (Card::Shock, &BLINK),
    ]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, bear, Zone::Battlefield);
    g.add_extra_turns(P, 2);
    schedule(&mut g);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    assert!(g.state.turn_schedule.as_ref().unwrap().current.is_none());
    assert!(!g.object_view(card).tapped);
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    let mut skipped = g.clone();
    spawn(&mut skipped, Q, Card::GrizzlyBears, Zone::Battlefield);
    let opponent = spawn(&mut skipped, Q, bear, Zone::Battlefield);
    reach(&mut skipped, |g| g.state.pending == Pending::Attackers);
    assert_eq!(skipped.state.active, Q);
    assert!(skipped.state.turn_schedule.is_none());
    branch(&mut skipped, Action::Attack { card: opponent });
    for _ in 0..2 {
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        assert_eq!(g.state.active, P);
        assert!(g.state.turn_schedule.as_ref().unwrap().current.is_some());
        assert!(!g.object_view(card).tapped);
        reject(&mut g, Action::Attack { card });
        let mut blank = g.clone();
        let object = blank.object_ref(card);
        blank.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
        branch(&mut blank, Action::Attack { card });
        let mut transferred = g.clone();
        let hasty = spawn(&mut transferred, Q, bear, Zone::Battlefield);
        transferred.change_controller(transferred.object_ref(hasty), P);
        assert!(transferred.keywords(hasty).contains(Keywords::HASTE));
        reject(&mut transferred, Action::Attack { card: hasty });
        branch(&mut transferred, Action::FinishAttackers);
        branch(&mut g, Action::FinishAttackers);
        let mut entering = g.clone();
        let blink = spawn(&mut entering, P, Card::Shock, Zone::Hand);
        entering.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
        cast(&mut entering, blink, Some(Target::Card(card)));
        settle(&mut entering);
        assert_ne!(entering.object_ref(card), object);
        assert_eq!(entering.state.attackers[0].card, card);
        assert!(!entering.state.players[P.index()].attacked_this_turn);
        reach(&mut entering, |g| g.state.pending == Pending::Blockers);
    }
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    assert_eq!(g.state.active, Q);
    assert!(g.state.turn_schedule.is_none());
}

#[test]
fn conditional_extra_block_capacity_counts_distinct_pairs_only_while_active() {
    const LURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
        }],
        ..CardRules::EMPTY
    };
    const ADDITIONAL: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledAdditionalBlocks(1)],
        }],
        ..CardRules::EMPTY
    };
    const MULTIPLE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
            &[Instruction::Monstrosity(AmountValue::Fixed(1))],
        )],
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(
                    KeywordGrant::source(Keywords::REACH).when(StatValue::SourceMonstrous),
                ),
                StaticAbilityFragment::BlockAdditionalAttackersWhen {
                    amount: 99,
                    condition: StatValue::SourceMonstrous,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let bear = Card::from_name("Bear Cub").unwrap();
    let provider = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[
        (bear, &MULTIPLE),
        (provider, &ADDITIONAL),
        (Card::GoblinPiker, &LURE),
    ]);
    let mut g = scenario(P);
    let blocker = spawn(&mut g, Q, bear, Zone::Battlefield);
    assert_eq!(g.blocker_capacity(blocker), 1);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: blocker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.blocker_capacity(blocker), 100);
    assert!(g.keywords(blocker).contains(Keywords::REACH));
    let mut blank = g.clone();
    let exact = blank.object_ref(blocker);
    blank.remove_abilities_exact(&[exact], exact, Q, AnimationDuration::Permanent);
    assert_eq!(blank.blocker_capacity(blocker), 1);
    assert!(!blank.keywords(blocker).contains(Keywords::REACH));
    let mut forced = g.clone();
    let lures = [(); 2].map(|_| spawn(&mut forced, P, Card::GoblinPiker, Zone::Battlefield));
    reach(&mut forced, |g| g.state.pending == Pending::Attackers);
    for card in lures {
        act(&mut forced, Action::Attack { card });
    }
    act(&mut forced, Action::FinishAttackers);
    reach(&mut forced, |g| g.state.pending == Pending::Blockers);
    for attacker in lures {
        reject(&mut forced, Action::FinishBlockers);
        branch(&mut forced, Action::Block { blocker, attacker });
    }
    branch(&mut forced, Action::FinishBlockers);
    let mut menace = g.clone();
    let partner = put(&mut menace, Q, "Serra Angel", Zone::Battlefield);
    let attacker = put(&mut menace, P, "Hill Giant", Zone::Battlefield);
    menace.state.objects[attacker as usize].gained_keywords = Keywords::MENACE;
    reach(&mut menace, |g| g.state.pending == Pending::Attackers);
    act(&mut menace, Action::Attack { card: attacker });
    act(&mut menace, Action::FinishAttackers);
    reach(&mut menace, |g| g.state.pending == Pending::Blockers);
    act(&mut menace, Action::Block { blocker, attacker });
    reject(&mut menace, Action::Block { blocker, attacker });
    reject(&mut menace, Action::FinishBlockers);
    branch(
        &mut menace,
        Action::Block {
            blocker: partner,
            attacker,
        },
    );
    branch(&mut menace, Action::FinishBlockers);
    let attackers: Vec<_> = (0..101)
        .map(|_| {
            let card = put(&mut g, P, "Serra Angel", Zone::Battlefield);
            g.state.attackers.push(Attacker {
                card,
                defender: Some(CombatDefender::Player(Q)),
                blocked: false,
            });
            card
        })
        .collect();
    g.state.step = Step::Blockers;
    g.state.pending = Pending::Blockers;
    let block = |attacker| Action::Block { blocker, attacker };
    branch(&mut g, block(attackers[0]));
    reject(&mut g, block(attackers[0]));
    for &id in attackers[1..100].iter().rev() {
        act(&mut g, block(id));
    }
    reject(&mut g, block(attackers[100]));
    let mut combined = g.clone();
    let grant = spawn(&mut combined, Q, provider, Zone::Battlefield);
    assert_eq!(combined.blocker_capacity(blocker), 101);
    let mut removed = combined.clone();
    removed.move_object(grant, Zone::Exile);
    reject(&mut removed, block(attackers[100]));
    act(&mut combined, block(attackers[100]));
    branch(&mut combined, Action::FinishBlockers);
    assert_eq!(combined.state.blocks.len(), 101);
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), 100);
}

const BAN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitOpposingNonflyingBlocksThisTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn nonflying_block_ban_uses_the_resolving_opponent_and_live_blocker() {
    let spell = Card::from_name("Lightning Strike").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &BAN)]);
    for controller in [P, Q] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let card = spawn(&mut g, controller, spell, Zone::Hand);
        if controller == Q {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, card, None);
        settle(&mut g);
        let mut mask = [false; 2];
        mask[controller.other().index()] = true;
        for player in [P, Q] {
            assert_eq!(
                g.observe(player).nonflying_block_prohibited_by_controller,
                Some(mask)
            );
            assert!(!g.observe(player).nonflying_cannot_block_this_turn);
        }
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let flyer = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
        assert_eq!(g.combat_restricted(other, false), controller == Q);
        let mut cleared = g.clone();
        cleared.finish_cleanup();
        assert_eq!(
            cleared.observe(P).nonflying_block_prohibited_by_controller,
            None
        );
        assert!(!cleared.combat_restricted(blocker, false));
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        reach(&mut g, |g| g.state.pending == Pending::Blockers);
        let ground = Action::Block { blocker, attacker };
        if controller == P {
            reject(&mut g, ground.clone());
            g.state.objects[blocker as usize].gained_keywords = Keywords::FLYING;
        }
        branch(&mut g, ground);
        branch(
            &mut g,
            Action::Block {
                blocker: flyer,
                attacker,
            },
        );
        branch(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn satisfied_or_land_restricted_rows_cannot_hide_a_later_required_attacker() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _fixture = fixture_rules::activate(&[(bear, &ISLAND_REQUIRED)]);
    for earlier_attack in [true, false] {
        for count in [64, 171] {
            let mut g = scenario(P);
            g.state
                .combat_rules
                .get_or_insert_default()
                .require_attack_until_cleanup = [1, 0];
            for _ in 0..count {
                if earlier_attack {
                    let card = put(&mut g, P, "Serra Angel", Zone::Battlefield);
                    let exact = g.object_ref(card);
                    g.state.attacked_this_turn.push(exact);
                } else {
                    spawn(&mut g, P, bear, Zone::Battlefield);
                }
            }
            let fresh = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
            g.state.objects[fresh as usize].summoning_sick = true;
            g.state.pending = Pending::Attackers;
            g.state.step = Step::Attackers;
            reject(&mut g, Action::FinishAttackers);
            act(&mut g, Action::Attack { card: fresh });
            branch(&mut g, Action::FinishAttackers);
            assert_eq!(g.state.attackers.len(), 1);
        }
    }
}

#[test]
fn summoning_sickness_cannot_hide_the_only_hasty_attacker() {
    later_required_attacker("Bear Cub", true);
}

#[test]
fn defenders_cannot_hide_the_only_eligible_attacker() {
    later_required_attacker("Wall of Wood", false);
}

fn later_required_attacker(name: &str, sick: bool) {
    for count in [64, 171] {
        let mut g = scenario(P);
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        for _ in 0..count {
            let card = put(&mut g, P, name, Zone::Battlefield);
            g.state.objects[card as usize].summoning_sick = sick;
        }
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        assert!(g.legal_actions().contains(&Action::FinishAttackers));
        for printed_haste in [true, false] {
            let mut trial = g.clone();
            let last = put(
                &mut trial,
                P,
                if printed_haste { "Raging Goblin" } else { name },
                Zone::Battlefield,
            );
            trial.state.objects[last as usize].summoning_sick = printed_haste || sick;
            if !printed_haste {
                if sick {
                    trial.state.objects[last as usize].gained_keywords = Keywords::HASTE;
                } else {
                    let exact = trial.object_ref(last);
                    trial
                        .state
                        .combat_rules
                        .as_mut()
                        .unwrap()
                        .attack_without_defender
                        .push(exact);
                }
            }
            reject(&mut trial, Action::FinishAttackers);
            let actions = trial.legal_actions();
            assert!(!actions.contains(&Action::FinishAttackers));
            assert!(actions.contains(&Action::Attack { card: last }));
            branch(&mut trial, Action::Attack { card: last });
            branch(&mut trial, Action::FinishAttackers);
            assert_eq!(trial.state.attackers.len(), 1);
            assert_eq!(trial.state.attackers[0].card, last);
        }
    }
}

#[test]
fn unrelated_keyword_providers_cannot_hide_a_later_hasty_attacker() {
    for (provider, recipient) in [
        ("Gallia of the Endless Dance", "Raging Goblin"),
        ("Gallia of the Endless Dance", "Satyr Wayfinder"),
        ("Saryth, the Viper's Fang", "Raging Goblin"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, provider, Zone::Battlefield);
        g.state.objects[source as usize].tapped = true;
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        for _ in 0..64 {
            let id = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = true;
        }
        let last = put(&mut g, P, recipient, Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        assert!(g.can_declare_attacker(P, last));
        reject(&mut g, Action::FinishAttackers);
        branch(&mut g, Action::Attack { card: last });
        branch(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn mandatory_attack_uses_current_colors_for_multicolored_haste() {
    for name in ["Raging Goblin", "Deathcult Rogue", "Bear Cub"] {
        let (mut g, _, last) = army_with_haste_source("Maze Rusher", name);
        if name == "Bear Cub" {
            assert!(g.legal_actions().contains(&Action::FinishAttackers));
            g.set_color_effects(&[last], 3, AnimationDuration::EndOfTurn);
        }
        if name != "Raging Goblin" {
            let mut mono = g.clone();
            mono.set_color_effects(&[last], 2, AnimationDuration::EndOfTurn);
            reject(&mut mono, Action::Attack { card: last });
            branch(&mut mono, Action::FinishAttackers);
        }
        check_only_attacker(g, last);
    }
}

#[test]
fn mandatory_attack_reserves_haste_for_the_equipped_creature() {
    for provider in [
        "Firion, Wild Rose Warrior",
        "Blacksmith's Talent",
        "Dalakos, Crafter of Wonders",
    ] {
        let (mut g, _, last) = army_with_haste_source(provider, "Bear Cub");
        assert!(g.legal_actions().contains(&Action::FinishAttackers));
        let sword = put(&mut g, P, "Short Sword", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(last)));
        check_only_attacker(g, last);
    }
}

#[test]
fn mandatory_attack_reserves_haste_for_the_creature_with_a_counter() {
    for provider in ["Gallia, the Merrymaker", "Invigorating Hot Spring"] {
        let (mut g, _, last) = army_with_haste_source(provider, "Bear Cub");
        assert!(g.legal_actions().contains(&Action::FinishAttackers));
        g.add_counter(last, CounterKind::PlusOne, 1);
        check_only_attacker(g, last);
    }
}

fn army_with_haste_source(provider: &str, name: &str) -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let source = put(&mut g, P, provider, Zone::Battlefield);
    g.state.objects[source as usize].tapped = true;
    if provider == "Blacksmith's Talent" {
        g.state.objects[source as usize].class_level = 3;
    }
    g.state
        .combat_rules
        .get_or_insert_default()
        .require_attack_until_cleanup = [1, 0];
    for _ in 0..64 {
        let id = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[id as usize].summoning_sick = true;
    }
    let last = put(&mut g, P, name, Zone::Battlefield);
    g.state.objects[last as usize].summoning_sick = true;
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
    (g, source, last)
}

fn check_only_attacker(mut g: Game, last: CardId) {
    assert!(g.can_declare_attacker(P, last));
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: last });
    branch(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.attackers.len(), 1);
    assert_eq!(g.state.attackers[0].card, last);
}

#[test]
fn inactive_dash_cast_and_speed_haste_cannot_hide_a_required_attacker() {
    // Exercise the Tarrasque's cast condition on nonlegendary bodies.
    let cast = authored::rules(Card::from_name("The Tarrasque").unwrap()).unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, cast)]);
    for name in ["Kolaghan Skirmisher", "Hill Giant", "Gastal Thrillseeker"] {
        let mut g = scenario(P);
        g.state.players[P.index()].speed = 3;
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        let mut first = None;
        for _ in 0..64 {
            let id = put(&mut g, P, name, Zone::Battlefield);
            first.get_or_insert(id);
            g.state.objects[id as usize].summoning_sick = true;
        }
        let last = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        let id = first.unwrap();
        reject(&mut g, Action::Attack { card: id });
        let mut active = g.clone();
        match name {
            "Kolaghan Skirmisher" => {
                active.state.objects[id as usize].cast_marker = Some(CastMarker::Dash)
            }
            "Hill Giant" => active.state.objects[id as usize].entered_from_cast_spell = true,
            _ => active.state.players[P.index()].speed = 4,
        }
        assert!(
            active
                .legal_actions()
                .contains(&Action::Attack { card: id })
        );
        check_only_attacker(g, last);
    }
}

fn animate_land_for_attack(g: &mut Game, id: CardId) {
    g.animate_object_until_next_turn(
        g.object_ref(id),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((3, 3)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        },
        P,
    );
}

#[test]
fn lost_creature_types_cannot_hide_a_required_animated_land() {
    // Put the Gods' devotion restriction on a nonlegendary red creature.
    const GOD: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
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
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GOD)]);
    for count in [64, 171] {
        for name in ["Bear Cub", "Hill Giant"] {
            let mut g = scenario(P);
            g.state
                .combat_rules
                .get_or_insert_default()
                .require_attack_until_cleanup = [1, 0];
            for _ in 0..count {
                let id = put(&mut g, P, name, Zone::Battlefield);
                if name == "Bear Cub" {
                    let reference = g.object_ref(id);
                    let timestamp = g.next_role_timestamp();
                    g.state.roles.get_or_insert_default().animations.push(
                        characteristic_layers::enchantment_noncreature_form(reference, timestamp),
                    );
                }
            }
            let last = put(&mut g, P, "Forest", Zone::Battlefield);
            g.state.pending = Pending::Attackers;
            g.state.step = Step::Attackers;
            assert!(g.legal_actions().contains(&Action::FinishAttackers));
            animate_land_for_attack(&mut g, last);
            Game::take_devotion_rows();
            Game::take_animation_reads();
            Game::limit_next_legality_check(320 * g.state.objects.len());
            let menu = g.legal_actions();
            let devotion_rows = Game::take_devotion_rows();
            let animation_reads = Game::take_animation_reads();
            assert!(
                devotion_rows <= 4 * g.state.objects.len(),
                "{name}: {devotion_rows}"
            );
            assert!(animation_reads <= 32 * count, "{name}: {animation_reads}");
            assert!(!menu.contains(&Action::FinishAttackers), "{count} {name}");
            assert!(
                menu.contains(&Action::Attack { card: last }),
                "{count} {name}"
            );
            check_only_attacker(g, last);
        }
    }
}

#[test]
fn ordinary_lands_cannot_hide_a_stationed_ship_or_animated_land() {
    for count in [64, 171] {
        for name in ["Galvanizing Sawship", "Forest"] {
            let mut g = scenario(P);
            g.state
                .combat_rules
                .get_or_insert_default()
                .require_attack_until_cleanup = [1, 0];
            let lands: Vec<_> = (0..count)
                .map(|_| put(&mut g, P, "Forest", Zone::Battlefield))
                .collect();
            let last = put(&mut g, P, name, Zone::Battlefield);
            g.state.pending = Pending::Attackers;
            g.state.step = Step::Attackers;
            assert!(g.legal_actions().contains(&Action::FinishAttackers));
            if name == "Galvanizing Sawship" {
                g.add_counter(last, CounterKind::Charge, 3);
            } else {
                animate_land_for_attack(&mut g, last);
            }
            assert!(g.can_declare_attacker(P, last));
            let menu = g.legal_actions();
            assert!(
                !menu.contains(&Action::FinishAttackers),
                "{count} lands, {name}"
            );
            assert!(
                menu.contains(&Action::Attack { card: last }),
                "{count} lands, {name}"
            );
            // A color change on each earlier land must not cause a
            // scan of every animation for every candidate.
            let mut colored = g.clone();
            colored.set_color_effects(&lands, 2, AnimationDuration::EndOfTurn);
            Game::take_animation_reads();
            Game::limit_next_legality_check(320 * colored.state.objects.len());
            assert_eq!(colored.legal_actions(), menu);
            assert!(Game::take_animation_reads() <= 32 * count);
            check_only_attacker(g, last);
        }
    }
}

#[test]
fn source_haste_checks_delve_receipts_and_station_counters() {
    for name in ["Soulflayer", "Galvanizing Sawship"] {
        let mut g = scenario(P);
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        for _ in 0..64 {
            let id = put(&mut g, P, name, Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = true;
        }
        let last = put(&mut g, P, name, Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        if name == "Soulflayer" {
            let source = g.object_ref(last);
            g.state
                .roles
                .get_or_insert_default()
                .record_delved_keywords(source, Keywords::HASTE);
        } else {
            g.add_counter(last, CounterKind::Charge, 3);
        }
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        check_only_attacker(g, last);
    }
}

#[test]
fn source_haste_conditions_share_counts_across_copies() {
    for name in [
        "Goblin Tomb Raider",
        "Ghitu Lavarunner",
        "Howling Galefang",
        "Fireblade Charger",
        "Bloodghast",
    ] {
        let mut g = scenario(P);
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        for _ in 0..171 {
            let id = put(&mut g, P, name, Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = true;
        }
        let last = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        Game::take_controlled_artifact_count_rows();
        Game::take_graveyard_count_rows();
        let size = g.state.objects.len();
        Game::limit_next_legality_check(320 * size);
        let menu = g.legal_actions();
        assert!(menu.contains(&Action::Attack { card: last }), "{name}");
        assert!(!menu.contains(&Action::FinishAttackers), "{name}");
        assert!(Game::take_controlled_artifact_count_rows() <= 4 * size);
        assert!(Game::take_graveyard_count_rows() <= 4 * size);
    }
}

#[test]
fn modified_defender_permission_reserves_the_only_eligible_wall() {
    let mut g = scenario(P);
    let provider = put(&mut g, P, "Guardians of Oboro", Zone::Battlefield);
    g.state.objects[provider as usize].tapped = true;
    g.state
        .combat_rules
        .get_or_insert_default()
        .require_attack_until_cleanup = [1, 0];
    for _ in 0..64 {
        put(&mut g, P, "Wall of Wood", Zone::Battlefield);
    }
    let last = put(&mut g, P, "Wall of Wood", Zone::Battlefield);
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
    branch(&mut g.clone(), Action::FinishAttackers);
    let mut counted = g.clone();
    counted.add_counter(last, CounterKind::PlusOne, 1);
    check_only_attacker(counted, last);
    let sword = put(&mut g, Q, "Short Sword", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(last)));
    check_only_attacker(g, last);
}

#[test]
fn inactive_haste_conditions_do_not_make_sick_creatures_candidates() {
    for provider in ["Barbarian Class", "Keldon Strike Team"] {
        let (mut g, source, last) = army_with_haste_source(provider, "Raging Goblin");
        let mut active = g.clone();
        if provider == "Barbarian Class" {
            active.state.objects[source as usize].class_level = 3;
        } else {
            // put records every battlefield entry this turn. Only the Team
            // was already in play in the inactive case.
            let team = g.object_ref(source);
            g.state
                .entered_this_turn
                .as_mut()
                .unwrap()
                .retain(|entry| entry.object != team);
        }
        let bear = active
            .legal_actions()
            .into_iter()
            .find_map(|action| match action {
                Action::Attack { card } if card != last => Some(card),
                _ => None,
            })
            .expect("an active grant lets a summoning-sick Bear Cub attack");
        assert!(
            active.keywords(bear).contains(Keywords::HASTE),
            "{provider}"
        );
        assert!(!g.keywords(bear).contains(Keywords::HASTE), "{provider}");
        reject(&mut active, Action::FinishAttackers);
        reject(&mut g, Action::Attack { card: bear });
        check_only_attacker(g, last);
    }
}

#[test]
fn multicolored_haste_reuses_color_providers_and_per_creature_effects() {
    for (sources, bodies) in [(40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(P);
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        let rusher = put(&mut g, P, "Maze Rusher", Zone::Battlefield);
        g.state.objects[rusher as usize].tapped = true;
        for _ in 0..sources {
            put(&mut g, P, "Leyline of the Guildpact", Zone::Battlefield);
        }
        let mono: Vec<_> = (0..bodies)
            .map(|_| {
                let id = put(&mut g, P, "Bear Cub", Zone::Battlefield);
                g.state.objects[id as usize].summoning_sick = true;
                id
            })
            .collect();
        g.set_color_effects(&mono, 2, AnimationDuration::EndOfTurn);
        let last = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        Game::take_characteristic_provider_rows();
        Game::take_animation_reads();
        Game::limit_next_legality_check(320 * g.state.objects.len());
        let menu = g.legal_actions();
        assert!(!menu.contains(&Action::FinishAttackers));
        assert!(menu.contains(&Action::Attack { card: last }));
        assert!(!menu.contains(&Action::Attack { card: mono[0] }));
        assert_eq!(Game::take_characteristic_provider_rows(), sources);
        let reads = Game::take_animation_reads();
        assert!(
            reads <= 32 * bodies,
            "{sources} providers, {bodies} bodies, {reads} reads"
        );
    }
}

#[test]
fn many_subtype_haste_sources_share_an_attack_inventory() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::OTHER_YOURS.with_subtype("Satyr"),
                Keywords::HASTE,
            ))],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    for (sources, bodies) in [(40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(P);
        g.state
            .combat_rules
            .get_or_insert_default()
            .require_attack_until_cleanup = [1, 0];
        for _ in 0..sources {
            let id = put(&mut g, P, "Hill Giant", Zone::Battlefield);
            g.state.objects[id as usize].tapped = true;
        }
        for _ in 0..bodies {
            let id = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = true;
        }
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        Game::limit_next_legality_check(220 * g.state.objects.len());
        assert!(g.legal_actions().contains(&Action::FinishAttackers));
        let last = put(&mut g, P, "Satyr Wayfinder", Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        Game::limit_next_legality_check(220 * g.state.objects.len());
        let menu = g.legal_actions();
        assert!(!menu.contains(&Action::FinishAttackers));
        assert!(menu.contains(&Action::Attack { card: last }));
    }
}

#[test]
fn attack_readiness_indexes_exact_permissions_and_ordered_haste() {
    for (walls, sick) in [(40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(P);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Wall of Wood", Zone::Battlefield);
        let exact = g.object_ref(other);
        let rules = g.state.combat_rules.get_or_insert_default();
        rules.require_attack_until_cleanup = [1, 0];
        rules
            .attack_without_defender
            .extend(std::iter::repeat_n(exact, walls));
        for _ in 0..walls {
            put(&mut g, P, "Wall of Wood", Zone::Battlefield);
        }
        for _ in 0..sick {
            let id = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            g.state.objects[id as usize].summoning_sick = true;
        }
        let last = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.objects[last as usize].summoning_sick = true;
        g.state.pending = Pending::Attackers;
        g.state.step = Step::Attackers;
        act(&mut g, Action::Attack { card: bear });
        let check = |g: &Game, available: bool| {
            let finish = Action::FinishAttackers;
            Game::limit_next_legality_check(220 * g.state.objects.len());
            assert_eq!(
                g.check_work(|| g.visit_requested_actions(Some(&finish), |a| a == finish)),
                Some(!available)
            );
            Game::limit_next_legality_check(220 * g.state.objects.len());
            let menu = g.legal_actions();
            assert_eq!(menu.contains(&finish), !available);
            assert_eq!(menu.contains(&Action::Attack { card: last }), available);
        };
        check(&g, false);
        g.grant_keyword_effects(&[last], g.object_ref(bear), Keywords::HASTE);
        check(&g, true);
        g.remove_abilities_exact(
            &[g.object_ref(last)],
            exact,
            Q,
            AnimationDuration::EndOfTurn,
        );
        check(&g, false);
    }
}

#[test]
fn earlier_blocks_stand_and_later_blocks_recheck_control_and_flying() {
    let spell = Card::from_name("Lightning Strike").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &BAN), (Card::Divination, &MORE_COMBAT)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let transferred = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    schedule(&mut g);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: first });
    act(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: first,
        },
    );
    act(&mut g, Action::FinishBlockers);
    let prior = g.state.blocks.clone();
    let card = spawn(&mut g, P, spell, Zone::Hand);
    g.state.players[P.index()].mana = [8; 6];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.blocks, prior);
    reach(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(blocker).damage, 1);
    assert!(g.combat_restricted(blocker, false));
    assert!(!g.combat_restricted(transferred, false));
    g.change_controller(g.object_ref(blocker), P);
    g.change_controller(g.object_ref(transferred), Q);
    assert!(!g.combat_restricted(blocker, false));
    assert!(g.combat_restricted(transferred, false));
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: second });
    act(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    let block = Action::Block {
        blocker: transferred,
        attacker: second,
    };
    reject(&mut g, block.clone());
    g.state.objects[transferred as usize].gained_keywords = Keywords::FLYING;
    assert!(g.legal_actions().contains(&block));
    g.state.objects[transferred as usize].gained_keywords = Keywords::NONE;
    reject(&mut g, block.clone());
    g.state.objects[transferred as usize].gained_keywords = Keywords::FLYING;
    branch(&mut g, block);
    branch(&mut g, Action::FinishBlockers);
}

#[test]
fn global_nonflying_restriction_still_applies_to_both_controllers() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Seismic Elemental", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert!(g.observe(P).nonflying_cannot_block_this_turn);
    assert_eq!(g.observe(Q).nonflying_block_prohibited_by_controller, None);
    for player in [P, Q] {
        let ground = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let flyer = put(&mut g, player, "Serra Angel", Zone::Battlefield);
        assert!(g.combat_restricted(ground, false));
        assert!(!g.combat_restricted(flyer, false));
    }
}
