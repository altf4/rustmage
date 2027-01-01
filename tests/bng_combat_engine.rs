//! Public, incremental combat declarations with static, attached and temporary rules.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const BODY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn combat(game: &mut Game, attackers: &[CardId]) {
    begin(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    passes(game);
    assert_eq!(game.state.pending, Pending::Blockers);
}

fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

#[track_caller]
fn branch(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut alternate = scenario(P);
    alternate.restore(&before).unwrap();
    alternate
        .apply_index(game.actor().unwrap(), alternate.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), before);
    act(game, action);
    assert_eq!(game.snapshot(), alternate.snapshot());
    alternate.restore(&before).unwrap();
    assert_eq!(alternate.snapshot(), before);
}

const ISLANDS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerBelow(StatValue::Count(
                CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(LAND_KIND)
                },
            )),
        ],
    }],
    ..BODY
};

#[test]
fn dynamic_evasion_counts_current_typed_lands_at_declaration_only() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ISLANDS)]);
    let mut game = scenario(P);
    let attacker = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    put(&mut game, P, "Island", Zone::Battlefield);
    put(&mut game, P, "Hallowed Fountain", Zone::Battlefield);
    put(&mut game, Q, "Island", Zone::Battlefield);
    let weak = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let equal = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    reject(&mut game, block(weak, attacker));
    let mut changed = game.clone();
    put(&mut changed, P, "Island", Zone::Battlefield);
    reject(&mut changed, block(equal, attacker));
    changed.add_counter(equal, CounterKind::PlusOne, 1);
    branch(&mut changed, block(equal, attacker));
    branch(&mut game, block(equal, attacker));
    act(&mut game, Action::FinishBlockers);
    put(&mut game, P, "Island", Zone::Battlefield);
    assert_eq!(game.state.blocks.as_slice(), &[(equal, attacker)]);
}

const ALL: CardRules = CardRules {
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF)
                    .when(StatValue::Not(&StatValue::SourceAttackingOrBlocking)),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByEachDefenderOrNone],
        },
    ],
    ..BODY
};

#[test]
fn optional_whole_defense_counts_tapped_creatures_and_reserves_remaining_pairs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALL)]);
    for n in [8, 40, 171] {
        let mut game = scenario(P);
        let all = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let defenders: Vec<_> = (0..n)
            .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        assert!(game.keywords(all).contains(Keywords::HEXPROOF));
        combat(&mut game, &[all, other]);
        assert!(!game.keywords(all).contains(Keywords::HEXPROOF));
        assert!(game.legal_actions().contains(&Action::FinishBlockers));
        let mut unable = game.clone();
        unable.state.objects[defenders[n - 1] as usize].tapped = true;
        reject(&mut unable, block(defenders[0], all));
        act(&mut unable, Action::FinishBlockers);
        let mut committed = game.clone();
        act(&mut committed, block(defenders[1], other));
        reject(&mut committed, block(defenders[0], all));
        Game::take_block_pair_checks();
        assert!(game.legal_actions().contains(&block(defenders[0], all)));
        assert!(Game::take_block_pair_checks() <= n + 128);
        branch(&mut game, block(defenders[0], all));
        reject(&mut game, Action::FinishBlockers);
        reject(&mut game, block(defenders[1], other));
        let mut restart = game.clone();
        act(&mut restart, Action::CancelBlockDeclaration);
        assert!(restart.legal_actions().contains(&Action::FinishBlockers));
        for &id in &defenders[1..] {
            act(&mut game, block(id, all));
        }
        branch(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.len(), n);
    }
}

#[test]
fn active_blocker_keeps_blocking_after_its_attacker_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    act(&mut game, block(blocker, attacker));
    assert!(game.keywords(blocker).contains(Keywords::HEXPROOF));
    act(&mut game, Action::FinishBlockers);
    assert!(!game.keywords(blocker).contains(Keywords::HEXPROOF));
    game.remove_from_combat(attacker, game.object_ref(attacker));
    assert!(!game.keywords(blocker).contains(Keywords::HEXPROOF));
    game.remove_from_combat(blocker, game.object_ref(blocker));
    assert!(game.keywords(blocker).contains(Keywords::HEXPROOF));
}

const LURE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedAttackerMustBeBlockedByAll],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_lures_score_each_able_pair_even_on_an_opposing_bearer() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE), (Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let [left, right] = [(); 2].map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    for target in [first, first, second] {
        let id = spawn(&mut game, Q, aura, Zone::Battlefield);
        game.state.objects[id as usize].attached_to = Some(game.object_ref(target));
    }
    combat(&mut game, &[first, second]);
    reject(&mut game, Action::FinishBlockers);
    reject(&mut game, block(left, second));
    branch(&mut game, block(left, first));
    reject(&mut game, Action::FinishBlockers);
    branch(&mut game, block(right, first));
    act(&mut game, Action::FinishBlockers);
}

const EXCHANGE: CardRules = CardRules {
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::may_if(OptionalCondition::SourceCanExchangeWithCastSpell, 1),
            Instruction::ExchangeControlWithCastSpell,
        ],
    )],
    ..BODY
};

#[test]
fn exchange_uses_the_new_controller_for_retargeting_and_keeps_the_original_cast() {
    const PUMP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
            &[Instruction::grow(Subject::Targets, 3, 3)],
        ),
        ..CardRules::EMPTY
    };
    let pump = Card::from_name("Giant Growth").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXCHANGE), (pump, &PUMP)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, P, pump, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(own)));
    let exact = game.object_ref(spell);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.stats(own).power, 5);
    assert_eq!(decline.object_view(source).controller, Q);
    branch(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_ref(spell), exact);
    assert_eq!(game.object_view(source).controller, P);
    assert_eq!(game.object_view(spell).controller, Q);
    assert_eq!(game.actor(), Some(Q));
    assert_eq!(game.state.stack[0].cast.unwrap().caster, P);
    let mut unchanged = game.clone();
    act(&mut unchanged, Action::FinishStackTargets);
    settle(&mut unchanged);
    assert_eq!(unchanged.stats(own).power, 2);
    let change = |id| Action::SetStackTarget {
        index: 0,
        target: Target::Card(id),
    };
    reject(&mut game, change(source));
    branch(&mut game, change(opposing));
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.stats(opposing).power, 6);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).owner, P);
}

#[test]
fn exchange_accepts_untargeted_permanents_and_requires_both_exact_objects() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXCHANGE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, spell, None);
    for (answer, target) in [
        ("Unsummon", Target::Card(source)),
        ("Counterspell", Target::Spell(spell)),
    ] {
        let mut lost = game.clone();
        let card = put(&mut lost, Q, answer, Zone::Hand);
        act(&mut lost, Action::Pass);
        cast(&mut lost, card, Some(target));
        settle(&mut lost);
        assert_eq!(lost.object_view(source).controller, Q);
        assert_eq!(lost.object_view(spell).controller, P);
    }
    passes(&mut game);
    branch(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(game.object_view(spell).controller, Q);
    assert_eq!(game.object_view(source).controller, P);
}

const BLOCK_TOKENS: CardRules = CardRules {
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreature,
        &[Instruction::CreateTokensBlockingEventAttacker {
            token: Card::from_catalogue_id(5318),
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..BODY
};

#[test]
fn entering_blockers_ignore_flying_and_declaration_and_still_enter_for_missing_attackers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCK_TOKENS)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let attacker = put(&mut game, P, "Wind Drake", Zone::Battlefield);
    put(&mut game, Q, "Anointed Procession", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    act(&mut game, block(blocker, attacker));
    act(&mut game, Action::FinishBlockers);
    let start = game.state.objects.len() as CardId;
    for departed in [blocker, attacker] {
        let mut attempt = game.clone();
        attempt.remove_from_combat(departed, attempt.object_ref(departed));
        act(&mut attempt, Action::Pass);
        branch(&mut attempt, Action::Pass);
        for id in start..start + 2 {
            let token = attempt.object_view(id);
            assert!(token.is_token() && !token.tapped);
            assert!(!attempt.declared_block_this_combat(token.reference));
            assert_eq!(attempt.state.blocking.contains(&id), departed == blocker);
            assert_eq!(
                attempt.state.blocks.contains(&(id, attacker)),
                departed == blocker
            );
        }
    }
}

#[test]
fn each_block_relationship_preserves_its_own_event_attacker() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCK_TOKENS)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let attackers =
        ["Hill Giant", "Bear Cub"].map(|name| put(&mut game, P, name, Zone::Battlefield));
    combat(&mut game, &attackers);
    for attacker in attackers {
        act(&mut game, block(blocker, attacker));
    }
    act(&mut game, Action::FinishBlockers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        let action = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
            .unwrap();
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(game.state.blocks.len(), 4);
    for attacker in attackers {
        assert_eq!(
            game.state
                .blocks
                .iter()
                .filter(|&&(id, other)| id != blocker && other == attacker)
                .count(),
            1
        );
    }
}

const VORTEX: CardRules = CardRules {
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::ShuffleSourceAndCombatOpponents],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Blue, ChoiceColor::Blue],
            )),
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::RequireTargetBlockSource],
        ),
    ],
    ..BODY
};

fn activate(game: &mut Game, card: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: u16::from(target.is_some()),
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn combat_shuffle_preserves_exact_last_known_opponents_and_each_owner() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &VORTEX)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let stolen = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.objects[stolen as usize].controller = Q;
    let opponent = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);

    let mut alone = game.clone();
    activate(&mut alone, source, None);
    settle(&mut alone);
    assert!(alone.state.players[P.index()].library.contains(&source));
    assert_eq!(
        alone.state.players[Q.index()].library,
        game.state.players[Q.index()].library
    );

    let islands = [(); 2].map(|_| put(&mut game, P, "Island", Zone::Battlefield));
    activate(&mut game, source, Some(stolen));
    settle(&mut game);
    combat(&mut game, &[source]);
    reject(&mut game, Action::FinishBlockers);
    for blocker in [stolen, opponent] {
        act(&mut game, block(blocker, source));
    }
    act(&mut game, Action::FinishBlockers);
    for card in islands {
        act(&mut game, Action::TapMana { card });
    }
    activate(&mut game, source, None);
    for bounce in [Some(source), Some(stolen), None] {
        let mut branch_game = game.clone();
        if let Some(id) = bounce {
            let response = put(&mut branch_game, P, "Unsummon", Zone::Hand);
            cast(&mut branch_game, response, Some(Target::Card(id)));
            passes(&mut branch_game);
        }
        act(&mut branch_game, Action::Pass);
        branch(&mut branch_game, Action::Pass);
        for (id, owner) in [(source, P), (stolen, P), (opponent, Q)] {
            if bounce == Some(id) {
                assert_eq!(branch_game.object_view(id).zone, Zone::Hand);
            } else {
                assert!(
                    branch_game.state.players[owner.index()]
                        .library
                        .contains(&id)
                );
                for viewer in [P, Q] {
                    assert!(
                        !branch_game
                            .observe(viewer)
                            .objects
                            .iter()
                            .any(|object| object.id == id)
                    );
                }
            }
        }
        assert_eq!(branch_game.object_view(idle).zone, Zone::Battlefield);
    }
}

#[test]
fn a_blocking_source_also_shuffles_the_creature_it_blocks() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &VORTEX)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let island = put(&mut game, Q, "Island", Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    act(&mut game, block(source, attacker));
    act(&mut game, Action::FinishBlockers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: island });
    activate(&mut game, source, None);
    settle(&mut game);
    assert!(game.state.players[Q.index()].library.contains(&source));
    assert!(game.state.players[P.index()].library.contains(&attacker));
}

const RETURN_COST: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttackReturnControlledEnchantment,
            StaticAbilityFragment::AttacksEachCombat,
        ],
    }],
    ..BODY
};

#[test]
fn each_attacker_returns_a_distinct_controlled_enchantment_and_partial_payment_rolls_back() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_COST)]);
    let mut game = scenario(P);
    let [first, second] =
        [(); 2].map(|()| spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield));
    let opposing = put(&mut game, Q, "Leyline of Anticipation", Zone::Battlefield);
    begin(&mut game);
    let attack = |card| Action::Attack { card };
    reject(&mut game, attack(first));
    let aura = put(&mut game, P, "Evanescent Intellect", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(first));
    // A requirement cannot oblige the active player to pay an attack cost.
    assert!(game.legal_actions().contains(&Action::FinishAttackers));
    act(&mut game, attack(first));
    reject(&mut game, attack(second));
    let borrowed = put(&mut game, Q, "Leyline of the Void", Zone::Battlefield);
    game.state.objects[borrowed as usize].controller = P;
    branch(&mut game, attack(second));
    let before = game.snapshot();
    branch(&mut game, Action::FinishAttackers);
    assert_eq!(
        game.observe(P).attack_payment.unwrap().return_enchantments,
        2
    );
    assert!(game.object_view(first).tapped);
    assert!(game.mana_payment_domain().is_none());
    reject(&mut game, Action::PayAttackCost { payment: [0; 6] });
    let choose = |id| Action::ChooseAttackReturn {
        object: game.object_ref(id),
    };
    let (mine, theirs, wrong) = (choose(aura), choose(borrowed), choose(opposing));
    reject(&mut game, wrong);
    branch(&mut game, mine.clone());
    assert_eq!(game.object_view(aura).zone, Zone::Hand);
    assert_eq!(
        game.observe(P).attack_payment.unwrap().return_enchantments,
        1
    );
    reject(&mut game, mine);
    let mut cancel = game.clone();
    act(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    branch(&mut game, theirs);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, Q);
    assert!(game.object_view(aura).attached_to.is_none());
    assert_eq!(game.state.attackers.len(), 2);
    assert!(game.observe(P).attack_payment.is_none());
}

#[test]
fn attack_mana_may_tap_the_returned_enchantment_but_may_not_consume_the_only_one() {
    const TAXED: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::AttackReturnControlledEnchantment,
                StaticAbilityFragment::SourceCombatDeclarationTax(1),
            ],
        }],
        ..BODY
    };
    const GREEN: Mana = [0, 0, 0, 0, 1, 0];
    const FUEL: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ActivatedAbility::untargeted(
                ActivationCost {
                    sacrifice: true,
                    ..ActivationCost::ZERO
                },
                &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
            ),
            ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(GREEN))]),
        ],
        ..CardRules::EMPTY
    };
    let fuel = Card::from_name("Leyline of Anticipation").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TAXED), (fuel, &FUEL)]);
    let mut game = scenario(P);
    let attacker = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let card = spawn(&mut game, P, fuel, Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    begin(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    let bounce = Action::ChooseAttackReturn {
        object: game.object_ref(card),
    };
    reject(&mut game, bounce.clone());
    let mana = |card, ability| Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: GREEN,
    };
    reject(&mut game, mana(card, 0));
    branch(&mut game, mana(card, 1));
    act(&mut game, Action::PayAttackCost { payment: GREEN });
    branch(&mut game, bounce);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.state.attackers[0].card, attacker);

    let mut pair = scenario(P);
    let attacker = spawn(&mut pair, P, Card::GrizzlyBears, Zone::Battlefield);
    let [first, second] = [(); 2].map(|_| spawn(&mut pair, P, fuel, Zone::Battlefield));
    put(&mut pair, Q, "Archangel of Tithes", Zone::Battlefield);
    pair.state.players[P.index()].mana = [0; 6];
    begin(&mut pair);
    branch(&mut pair, Action::Attack { card: attacker });
    branch(&mut pair, Action::FinishAttackers);
    assert_eq!(pair.observe(P).attack_payment.unwrap().generic, 2);
    for sacrifice in [false, true] {
        let mut funded = pair.clone();
        branch(&mut funded, mana(first, u16::from(!sacrifice)));
        if sacrifice {
            reject(&mut funded, mana(second, 0));
        }
        branch(&mut funded, mana(second, 1));
        branch(
            &mut funded,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 2, 0],
            },
        );
        let object = funded.object_ref(second);
        branch(&mut funded, Action::ChooseAttackReturn { object });
        assert_eq!(funded.object_view(second).zone, Zone::Hand);
        assert_eq!(
            funded.object_view(first).zone,
            if sacrifice {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn a_lure_still_requires_the_last_free_blocker_beyond_the_score_table() {
    const INTRINSIC: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
        }],
        ..BODY
    };
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE), (Card::GrizzlyBears, &INTRINSIC)]);
    for (attached, flying, last) in [
        (false, None, "Bear Cub"),
        (true, None, "Bear Cub"),
        (false, Some(0), "Bear Cub"),
        (true, Some(1), "Bear Cub"),
        (false, None, "Spirespine"),
        (true, None, "Spirespine"),
    ] {
        let mut game = scenario(P);
        let attacker = if attached {
            let id = put(&mut game, P, "Hill Giant", Zone::Battlefield);
            let source = spawn(&mut game, P, aura, Zone::Battlefield);
            game.state.objects[source as usize].attached_to = Some(game.object_ref(id));
            id
        } else {
            spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield)
        };
        let mut blockers: Vec<_> = (0..64)
            .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        blockers.push(put(&mut game, Q, last, Zone::Battlefield));
        let other = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
        let mut attackers = vec![attacker, other];
        if let Some(index) = flying {
            let drake = put(&mut game, P, "Wind Drake", Zone::Battlefield);
            let source = spawn(&mut game, P, aura, Zone::Battlefield);
            game.state.objects[source as usize].attached_to = Some(game.object_ref(drake));
            attackers.insert(index, drake);
        }
        combat(&mut game, &attackers);
        for &id in &blockers[..64] {
            act(&mut game, block(id, attacker));
        }
        reject(&mut game, Action::FinishBlockers);
        let mut wrong = game.clone();
        let assignment = block(blockers[64], other);
        if wrong.legal_actions().contains(&assignment) {
            act(&mut wrong, assignment);
            Game::take_block_pair_checks();
            reject(&mut wrong, Action::FinishBlockers);
            assert!(Game::take_block_pair_checks() <= 2 * (192 + 2 * blockers.len()));
            branch(&mut wrong, Action::CancelBlockDeclaration);
        } else {
            reject(&mut wrong, assignment);
        }
        branch(&mut game, block(blockers[64], attacker));
        branch(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.len(), 65);
    }
}

#[test]
fn a_lure_can_require_a_whole_group_larger_than_the_free_blocker_sample() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE), (Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let all = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let source = spawn(&mut game, P, aura, Zone::Battlefield);
    game.state.objects[source as usize].attached_to = Some(game.object_ref(all));
    let blockers: Vec<_> = (0..65)
        .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
        .collect();
    combat(&mut game, &[all]);
    let mut unable = game.clone();
    unable.state.objects[blockers[64] as usize].tapped = true;
    reject(&mut unable, block(blockers[0], all));
    branch(&mut unable, Action::FinishBlockers);

    reject(&mut game, Action::FinishBlockers);
    for blocker in blockers {
        act(&mut game, block(blocker, all));
    }
    branch(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks.len(), 65);
}

#[test]
fn whole_defense_requires_the_combined_tax_before_the_first_pair() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let all = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let angel = put(&mut game, P, "Archangel of Tithes", Zone::Battlefield);
    let defenders = [(); 3].map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    combat(&mut game, &[all, angel]);
    game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, block(defenders[0], all));
    let payment = [0, 0, 0, 0, 0, 3];
    game.state.players[Q.index()].mana = payment;
    for defender in defenders {
        branch(&mut game, block(defender, all));
    }
    let declared = game.snapshot();
    branch(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 3);
    let mut cancel = game.clone();
    act(&mut cancel, Action::AbortBlockPayment);
    assert_eq!(cancel.snapshot(), declared);
    branch(&mut game, Action::PayBlockCost { payment });
    assert_eq!(game.state.blocks.len(), 3);
}

#[test]
fn an_entering_blocker_triggers_the_attacker_for_the_new_pair() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCK_TOKENS)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let boar = put(&mut game, P, "Nessian Boar", Zone::Battlefield);
    combat(&mut game, &[boar]);
    act(&mut game, block(blocker, boar));
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(game.state.blocks.len(), 2);
    assert_eq!(game.state.players[Q.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn an_enchantment_attacker_can_return_as_payment_before_attack_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_COST)]);
    let mut game = scenario(P);
    let paid = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let enchantment = put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
    let object = game.object_ref(enchantment);
    begin(&mut game);

    for card in [paid, enchantment] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(enchantment).tapped);
    let mut prevented = game.clone();
    prevented.state.zone_rules.get_or_insert_default();
    with_prevented_zone_move(object, || {
        act(&mut prevented, Action::ChooseAttackReturn { object })
    });
    // CR 118.11. A replacement changing the move does not undo payment.
    assert_eq!(prevented.object_ref(enchantment), object);
    assert_eq!(prevented.state.attackers.len(), 2);
    assert!(prevented.observe(P).attack_payment.is_none());
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(enchantment).zone, Zone::Hand);
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.attackers[0].card, paid);
    assert!(!game.state.attacked_this_turn.contains(&object));
}

#[test]
fn attack_observers_include_a_copy_returned_while_paying_the_final_cost() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_COST)]);
    let mut game = scenario(P);
    let attacker = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let ravens = put(&mut game, Q, "Revenge of Ravens", Zone::Battlefield);
    let copy = put(&mut game, Q, "Clever Impersonator", Zone::Battlefield);
    game.add_counter(copy, CounterKind::PlusOne, 1);
    let prison = put(&mut game, P, "Banishing Light", Zone::Hand);
    cast(&mut game, prison, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(copy),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(copy).zone, Zone::Exile);
    begin(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    let before = game.snapshot();
    act(&mut game, Action::FinishAttackers);
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.actor(), Some(Q));
    assert!(game.state.attackers.is_empty());
    assert!(game.state.pending_triggers.is_empty());
    reject(&mut game, Action::FinishAttackers);
    let entry = game.snapshot();
    let model = game.object_ref(ravens);
    for object in [Some(model), None] {
        game.restore(&entry).unwrap();
        branch(&mut game, Action::ChooseEntryCopy { object });
        assert_eq!(game.state.attackers.len(), 1);
        assert!(game.observe(P).attack_payment.is_none());
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        let expected = if object.is_some() { 2 } else { 1 };
        assert_eq!(game.state.stack.len(), expected);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, 20 - expected as i128);
        assert_eq!(game.state.players[Q.index()].life, 20 + expected as i128);
    }
    game.restore(&before).unwrap();
    assert_eq!(game.object_view(copy).zone, Zone::Exile);
    assert_eq!(game.object_view(prison).zone, Zone::Battlefield);
    assert!(!game.object_view(attacker).tapped);

    // A nonfinal return resumes the same declaration after the foreign
    // entry decision. Both restored observers must then see both attackers.
    let second = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let extra = put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
    act(&mut game, Action::Attack { card: second });
    act(&mut game, Action::FinishAttackers);
    branch(&mut game, Action::ChooseAttackReturn { object });
    branch(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(model),
        },
    );
    assert_eq!(game.actor(), Some(P));
    assert_eq!(
        game.observe(P).attack_payment.unwrap().return_enchantments,
        1
    );
    assert!(game.state.attackers.is_empty());
    reject(&mut game, Action::ChooseAttackReturn { object });
    let remaining = game.object_ref(extra);
    branch(&mut game, Action::ChooseAttackReturn { object: remaining });
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(game.state.stack.len(), 4);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 16);
    assert_eq!(game.state.players[Q.index()].life, 24);
}

#[test]
fn a_serpent_can_return_an_enchantment_freed_by_the_previous_attack_payment() {
    let mut game = scenario(P);
    let [first, second] =
        [(); 2].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let [own, enemy] =
        [P, Q].map(|player| put(&mut game, player, "Spiteful Returned", Zone::Battlefield));
    let prison = put(&mut game, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut game, prison, None);
    settle(&mut game);
    for id in [own, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let stale = game.object_ref(own);
    begin(&mut game);
    act(&mut game, Action::Attack { card: first });
    let mut short = game.clone();
    short.move_object(own, Zone::Hand);
    short.move_object(own, Zone::Exile);
    // Neither an unrelated exile object nor an opponent's return can pay.
    reject(&mut short, Action::Attack { card: second });

    // CR 508.1j, 610.3. Lockdown's return releases the other enchantment
    // immediately, between the two attack costs.
    branch(&mut game, Action::Attack { card: second });
    let before = game.snapshot();
    branch(&mut game, Action::FinishAttackers);
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(prison).zone, Zone::Hand);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(own), stale);
    assert_eq!(
        game.observe(P).attack_payment.unwrap().return_enchantments,
        1
    );
    assert!(game.state.attackers.is_empty());
    let mut cancel = game.clone();
    act(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    reject(&mut game, Action::ChooseAttackReturn { object: stale });
    let object = game.object_ref(enemy);
    reject(&mut game, Action::ChooseAttackReturn { object });
    let object = game.object_ref(own);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
    assert_eq!(game.state.attackers.len(), 2);
    assert!(game.observe(P).attack_payment.is_none());
}

#[test]
fn released_enchantments_need_a_legal_entry_before_paying_later_returns() {
    let mut game = scenario(P);
    let [first, second, third] =
        [(); 3].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let aura = put(&mut game, P, "Wolfwillow Haven", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    let creature = put(&mut game, P, "Spiteful Returned", Zone::Battlefield);
    let prison = put(&mut game, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut game, prison, None);
    settle(&mut game);
    for id in [aura, creature] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    begin(&mut game);
    for card in [first, second] {
        act(&mut game, Action::Attack { card });
    }
    let mut no_host = game.clone();
    no_host.move_object(land, Zone::Hand);
    reject(&mut no_host, Action::Attack { card: third });
    let mut prevented = game.clone();
    put(&mut prevented, Q, "Containment Priest", Zone::Battlefield);
    reject(&mut prevented, Action::Attack { card: third });

    act(&mut game, Action::Attack { card: third });
    act(&mut game, Action::FinishAttackers);
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    let object = game.object_ref(land);
    branch(&mut game, Action::ChooseAuraAttachment { object });
    assert_eq!(game.object_view(aura).attached_to, Some(object));
    for id in [creature, aura] {
        let object = game.object_ref(id);
        branch(&mut game, Action::ChooseAttackReturn { object });
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.state.attackers.len(), 3);
}

#[test]
fn a_released_copy_can_become_the_next_serpent_payment() {
    let mut game = scenario(P);
    let [first, second] =
        [(); 2].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let copy = put(&mut game, P, "Clever Impersonator", Zone::Hand);
    cast(&mut game, copy, None);
    passes(&mut game);
    let object = Some(game.object_ref(bear));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    assert_eq!(game.object_view(copy).name, "Grizzly Bears");
    let prison = put(&mut game, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut game, prison, None);
    settle(&mut game);
    for id in [bear, copy] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    begin(&mut game);
    act(&mut game, Action::Attack { card: first });
    // The returning card cannot copy the departing prison.
    reject(&mut game, Action::Attack { card: second });
    let model = put(&mut game, Q, "Revenge of Ravens", Zone::Battlefield);
    branch(&mut game, Action::Attack { card: second });
    branch(&mut game, Action::FinishAttackers);
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    let object = Some(game.object_ref(model));
    branch(&mut game, Action::ChooseEntryCopy { object });
    assert_eq!(game.object_view(copy).name, "Revenge of Ravens");
    assert_eq!(game.object_view(copy).controller, P);
    let object = game.object_ref(copy);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(copy).zone, Zone::Hand);
    assert_eq!(game.object_view(copy).name, "Clever Impersonator");
    assert_eq!(game.state.attackers.len(), 2);
}

#[test]
fn a_released_god_below_devotion_can_pay_despite_containment_priest() {
    let mut game = scenario(P);
    let [first, second] =
        [(); 2].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let god = put(&mut game, P, "Mogis, God of Slaughter", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    }
    let seventh = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert!(game.object_view(god).is_creature());
    let prison = put(&mut game, P, "Touch the Spirit Realm", Zone::Hand);
    cast(&mut game, prison, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(god),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Exile);
    game.move_object(seventh, Zone::Hand);
    put(&mut game, Q, "Containment Priest", Zone::Battlefield);
    begin(&mut game);
    act(&mut game, Action::Attack { card: first });
    branch(&mut game, Action::Attack { card: second });
    branch(&mut game, Action::FinishAttackers);
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(god).zone, Zone::Battlefield);
    assert_eq!(game.object_view(god).kinds, ENCHANTMENT_KIND);
    let object = game.object_ref(god);
    branch(&mut game, Action::ChooseAttackReturn { object });
    assert_eq!(game.object_view(god).zone, Zone::Hand);
    assert_eq!(game.state.attackers.len(), 2);
}

#[test]
fn a_linked_aura_needs_its_host_until_the_enchantment_releasing_it_returns() {
    let mut game = scenario(P);
    let attackers = [(); 3].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let courser = put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
    let aura = put(&mut game, P, "Runner's Bane", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(courser)));
    settle(&mut game);
    let prison = put(&mut game, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut game, prison, None);
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Exile);
    begin(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    branch(&mut game, Action::FinishAttackers);
    let host = game.object_ref(courser);
    reject(&mut game, Action::ChooseAttackReturn { object: host });
    let object = game.object_ref(prison);
    branch(&mut game, Action::ChooseAttackReturn { object });
    branch(&mut game, Action::ChooseAuraAttachment { object: host });
    assert_eq!(game.object_view(aura).attached_to, Some(host));
    let object = game.object_ref(aura);
    branch(&mut game, Action::ChooseAttackReturn { object });
    branch(&mut game, Action::ChooseAttackReturn { object: host });
    assert_eq!(game.state.attackers.len(), 3);
}

#[test]
fn only_the_payer_sees_a_partial_menu_when_the_last_aura_host_scan_is_skipped() {
    fn link(game: &mut Game, source: ObjectRef, name: &str) {
        let id = put(game, P, name, Zone::Exile);
        game.state.exile_links.push(ExileLink {
            source,
            exiled: game.object_ref(id),
            return_zone: Zone::Battlefield,
            ability_origin: None,
        });
    }

    let mut game = scenario(P);
    let attackers = [(); 9].map(|_| put(&mut game, P, "Floodtide Serpent", Zone::Battlefield));
    let courser = put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
    let prisons = [(); 7].map(|_| {
        let id = put(&mut game, P, "Temporary Lockdown", Zone::Battlefield);
        let source = game.object_ref(id);
        // There are no lands on this board. All 63 distinct pairs need a host scan.
        for name in [
            "Abundant Growth",
            "Fertile Ground",
            "Footfall Crater",
            "Psychic Venom",
            "Skygames",
            "Unbridled Growth",
            "Wild Growth",
            "Wind Zendikon",
            "Wolfwillow Haven",
        ] {
            link(&mut game, source, name);
        }
        source
    });
    link(&mut game, prisons[0], "Runner's Bane");
    let first = Action::ChooseAttackReturn {
        object: game.object_ref(courser),
    };
    // Only the Courser can wear Runner's Bane. Pacifism can also attach to
    // a Serpent, making it possible to return the Courser first.
    for (extra, earlier) in [(false, false), (true, true), (true, false)] {
        let mut g = game.clone();
        if extra {
            link(&mut g, prisons[0], "Pacifism");
        }
        if earlier {
            g.state.exile_links.swap(63, 64);
        }
        begin(&mut g);
        for card in attackers {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        let menu = g.legal_action_space();
        assert_eq!(menu.choices.contains(&first), earlier);
        assert_eq!(menu.manual_actions, extra && !earlier);
        assert_eq!(g.observe(P).manual_actions, extra && !earlier);
        assert!(!g.observe(Q).manual_actions);
    }
}

#[test]
fn linked_aura_host_checks_share_the_power_query_for_the_board() {
    let card = Card::from_name("Runner's Bane").unwrap();
    for (sources, bodies) in [(40, 40), (40, 171), (171, 40), (171, 171)] {
        let mut game = scenario(P);
        let prison = put(&mut game, P, "Temporary Lockdown", Zone::Battlefield);
        for _ in 0..sources {
            put(&mut game, Q, "Glorious Anthem", Zone::Battlefield);
        }
        for _ in 0..bodies {
            put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
        }
        for expected in [false, true] {
            if expected {
                put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
            }
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(250 * game.state.objects.len());
            let eligible = game
                .check_work(|| {
                    ability_evaluation::during_visit(&game, || {
                        Game::attack_return_aura_has_host(&game, P, card, game.object_ref(prison))
                    })
                })
                .expect("share one query across possible Aura hosts");
            assert_eq!(eligible, expected);
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 3 * game.state.objects.len(),
                "{visits} provider visits"
            );
        }
    }
}

#[test]
fn fixed_controlled_bonuses_preserve_other_and_follow_the_live_controller() {
    for n in [40, 171] {
        let mut game = scenario(P);
        let anthem = put(&mut game, P, "Glorious Anthem", Zone::Battlefield);
        let marshals: Vec<_> = (0..n)
            .map(|_| put(&mut game, P, "Benalish Marshal", Zone::Battlefield))
            .collect();
        let courser = put(&mut game, P, "Nyxborn Courser", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let before = game.snapshot();
        for attacking in [false, true] {
            if attacking {
                for &card in &marshals {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(250 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for &id in &marshals {
                    assert_eq!(query.stats(id).power, 3 + n);
                }
                assert_eq!(query.stats(courser).toughness, 5 + n);
                assert_eq!(query.stats(enemy).power, 2);
            })
            .expect("one index per immutable board");
            assert!(Game::take_layered_stat_work().0 <= 3 * game.state.objects.len());
        }
        game.change_controller(game.object_ref(anthem), Q);
        game.remove_abilities_exact(
            &[game.object_ref(marshals[0])],
            game.object_ref(enemy),
            Q,
            AnimationDuration::EndOfTurn,
        );
        let query = game.characteristic_query().with_stat_provider_index();
        assert_eq!(query.stats(courser).power, n + 1);
        assert_eq!(query.stats(marshals[1]).power, n + 1);
        assert_eq!(query.stats(enemy).power, 3);
        game.restore(&before).unwrap();
        assert_eq!(
            game.characteristic_query()
                .with_stat_provider_index()
                .stats(courser)
                .power,
            n + 3
        );
    }
}

#[test]
fn returning_a_control_aura_must_leave_enough_enchantments_for_later_attack_costs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_COST)]);
    let mut game = scenario(P);
    let attackers = [(); 2].map(|_| spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield));
    let stolen = put(&mut game, Q, "Leyline of Anticipation", Zone::Battlefield);
    let aura = put(&mut game, P, "In Bolas's Clutches", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(stolen)));
    settle(&mut game);
    assert_eq!(game.object_view(stolen).controller, P);
    begin(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    let mut spare = game.clone();
    let extra = put(&mut spare, P, "Nyxborn Courser", Zone::Battlefield);
    let give_up = Action::ChooseAttackReturn {
        object: game.object_ref(aura),
    };
    let give_back = Action::ChooseAttackReturn {
        object: game.object_ref(stolen),
    };
    branch(&mut game, Action::FinishAttackers);
    assert!(!game.legal_actions().contains(&give_up));
    reject(&mut game, give_up.clone());
    branch(&mut game, give_back.clone());
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).owner, Q);
    branch(&mut game, give_up.clone());
    assert_eq!(game.state.attackers.len(), 2);

    branch(&mut spare, Action::FinishAttackers);
    branch(&mut spare, give_up);
    assert_eq!(spare.object_view(stolen).controller, Q);
    reject(&mut spare, give_back);
    let object = spare.object_ref(extra);
    branch(&mut spare, Action::ChooseAttackReturn { object });
    assert_eq!(spare.state.attackers.len(), 2);
}

#[test]
fn wide_control_return_menu_bounds_projections_and_accepts_an_exact_late_proposal() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_COST)]);
    let mut game = scenario(P);
    let attackers = [(); 2].map(|_| spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield));
    let stolen = put(&mut game, Q, "Leyline of Anticipation", Zone::Battlefield);
    let target = game.object_ref(stolen);
    let auras = [(); 65].map(|_| {
        let aura = put(&mut game, P, "Lay Claim", Zone::Battlefield);
        game.state.objects[aura as usize].attached_to = Some(target);
        game.object_ref(aura)
    });
    game.refresh_controllers_after(None);
    assert_eq!(game.object_view(stolen).controller, P);
    begin(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    Game::take_control_attachment_visits();
    let menu = game.legal_action_space();
    let visits = Game::take_control_attachment_visits();
    assert!(visits > 0 && visits <= 64 * auras.len(), "{visits}");
    assert!(menu.manual_actions);
    let early = Action::ChooseAttackReturn { object: auras[0] };
    let late = Action::ChooseAttackReturn { object: auras[64] };
    assert!(menu.choices.contains(&early));
    assert!(!menu.choices.contains(&late));
    let before = game.snapshot();
    act(&mut game, late);
    assert_eq!(game.object_view(auras[64].card).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).controller, P);
    branch(&mut game, early);
    assert_eq!(game.state.attackers.len(), 2);
    game.restore(&before).unwrap();
    assert_eq!(game.object_view(auras[64].card).attached_to, Some(target));
}

#[test]
fn disjoint_lures_require_both_ground_and_flying_blockers_beyond_the_score_table() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE)]);
    for (pikers, cubs, menace) in [(7, 1, false), (1, 64, false), (7, 2, true), (1, 64, true)] {
        let mut game = scenario(P);
        let mut attackers: Vec<_> = (0..pikers)
            .map(|_| put(&mut game, P, "Goblin Piker", Zone::Battlefield))
            .collect();
        let ground = put(&mut game, P, "Skyscythe Engulfer", Zone::Battlefield);
        let flying = put(&mut game, P, "Wind Drake", Zone::Battlefield);
        if menace {
            let mace = put(&mut game, P, "Ravager's Mace", Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(mace), game.object_ref(ground)));
        }
        for target in [ground, flying] {
            let source = spawn(&mut game, P, aura, Zone::Battlefield);
            game.state.objects[source as usize].attached_to = Some(game.object_ref(target));
            attackers.push(target);
        }
        let defenders: Vec<_> = (0..cubs)
            .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        let drake = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
        combat(&mut game, &attackers);
        for id in defenders {
            act(&mut game, block(id, ground));
        }
        let mut wrong = game.clone();
        let assignment = block(drake, attackers[0]);
        if wrong.legal_actions().contains(&assignment) {
            act(&mut wrong, assignment);
            Game::take_block_pair_checks();
            reject(&mut wrong, Action::FinishBlockers);
            assert!(Game::take_block_pair_checks() <= 2 * (192 + 2 * (cubs + 1)));
        } else {
            reject(&mut wrong, assignment);
        }
        branch(&mut game, block(drake, flying));
        branch(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.len(), cubs + 1);
    }
}

#[test]
fn opposing_block_chooser_must_also_satisfy_the_lure_with_the_last_defender() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE)]);
    let mut game = scenario(P);
    let chief = put(&mut game, P, "Brutal Hordechief", Zone::Battlefield);
    let payment = [0, 0, 0, 2, 0, 3];
    game.state.players[P.index()].mana = payment;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: chief,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    choose(&mut game, |a| {
        matches!(a, Action::ChooseActivationCost { .. })
    });
    act(&mut game, Action::PayCosts { payment });
    settle(&mut game);
    let lure = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, P, aura, Zone::Battlefield);
    game.state.objects[source as usize].attached_to = Some(game.object_ref(lure));
    let other = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let blockers = [(); 65].map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    begin(&mut game);
    for card in [lure, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    passes(&mut game);
    assert_eq!(game.actor(), Some(P));
    for &id in &blockers[..64] {
        act(&mut game, block(id, lure));
    }
    let mut wrong = game.clone();
    act(&mut wrong, block(blockers[64], other));
    assert!(wrong.observe(Q).blocks.is_empty());
    reject(&mut wrong, Action::FinishBlockers);
    branch(&mut game, block(blockers[64], lure));
    branch(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).blocks.len(), 65);
}

#[test]
fn a_blocker_with_an_extra_slot_must_satisfy_both_lures_outside_the_score_table() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE)]);
    let mut game = scenario(P);
    let mut attackers: Vec<_> = (0..7)
        .map(|_| put(&mut game, P, "Goblin Piker", Zone::Battlefield))
        .collect();
    let [first, second] = [(); 2].map(|_| {
        let target = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let source = spawn(&mut game, P, aura, Zone::Battlefield);
        game.state.objects[source as usize].attached_to = Some(game.object_ref(target));
        attackers.push(target);
        target
    });
    let defender = put(&mut game, Q, "Trueheart Duelist", Zone::Battlefield);
    combat(&mut game, &attackers);
    branch(&mut game, block(defender, first));
    reject(&mut game, Action::FinishBlockers);
    reject(&mut game, block(defender, first));
    branch(&mut game, block(defender, second));
    branch(&mut game, Action::FinishBlockers);
    assert_eq!(
        game.state.blocks.as_slice(),
        &[(defender, first), (defender, second)]
    );
}

#[test]
fn two_menace_lures_can_share_an_eligible_defender_but_need_distinct_pairs() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE)]);
    let mut game = scenario(P);
    let mut attackers: Vec<_> = (0..7)
        .map(|_| put(&mut game, P, "Goblin Piker", Zone::Battlefield))
        .collect();
    let [ground, flying] = ["Skyscythe Engulfer", "Wind Drake"].map(|name| {
        let target = put(&mut game, P, name, Zone::Battlefield);
        let source = spawn(&mut game, P, aura, Zone::Battlefield);
        game.state.objects[source as usize].attached_to = Some(game.object_ref(target));
        let mace = put(&mut game, P, "Ravager's Mace", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(mace), game.object_ref(target)));
        attackers.push(target);
        target
    });
    let spider = put(&mut game, Q, "Giant Spider", Zone::Battlefield);
    let bears = [(); 2].map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    let drake = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    combat(&mut game, &attackers);
    for blocker in bears {
        act(&mut game, block(blocker, ground));
    }
    let mut wrong = game.clone();
    act(&mut wrong, block(spider, ground));
    act(&mut wrong, block(drake, attackers[0]));
    reject(&mut wrong, Action::FinishBlockers);
    branch(&mut game, block(spider, flying));
    branch(&mut game, block(drake, flying));
    branch(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks.len(), 4);
}

#[test]
fn whole_defense_lure_checks_share_one_attachment_pass_across_all_defenders() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE)]);
    for (attachments, defenders) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(P);
        // Place the lure after eight attackers to exercise the full-defense
        // witness even in the narrower case.
        for _ in 0..8 {
            let card = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
            game.state.attackers.push(Attacker {
                card,
                defender: Some(CombatDefender::Player(Q)),
                blocked: false,
            });
        }
        let lure = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        game.state.attackers.push(Attacker {
            card: lure,
            defender: Some(CombatDefender::Player(Q)),
            blocked: false,
        });
        for _ in 0..attachments {
            let source = spawn(&mut game, P, aura, Zone::Battlefield);
            game.state.objects[source as usize].attached_to = Some(game.object_ref(lure));
        }
        game.state.step = Step::Blockers;
        game.state.pending = Pending::Blockers;
        for _ in 0..defenders {
            let id = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
            game.record_block(id, lure);
        }
        Game::take_live_attachment_rule_rows();
        Game::take_attachment_effect_rows();
        Game::take_static_block_rule_rows();
        Game::take_block_pair_checks();
        let finish = Action::FinishBlockers;
        assert_eq!(
            game.check_work(|| game.visit_requested_actions(Some(&finish), |a| a == finish)),
            Some(true),
        );
        let rows = Game::take_static_block_rule_rows() + Game::take_live_attachment_rule_rows();
        // The same attacker's keywords and stats can read its attachments
        // at the fixed group checks, never once per opposing creature.
        let effects = Game::take_attachment_effect_rows();
        assert!(
            effects <= 16 * attachments,
            "{attachments} attachments, {defenders} defenders, {effects} effect rows"
        );
        let pairs = Game::take_block_pair_checks();
        assert!(pairs >= defenders && pairs <= 192 + defenders, "{pairs}");
        assert_eq!(
            rows, attachments,
            "{attachments} attachments, {defenders} defenders"
        );
    }
}

#[test]
fn a_lure_rechecks_aura_and_equipment_evasion_after_power_and_ability_changes() {
    let lure = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(lure, &LURE)]);
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let bearer = game.object_ref(attacker);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let source = game.object_ref(blocker);
    let aura = put(&mut game, P, "Security Bypass", Zone::Battlefield);
    let effect = spawn(&mut game, P, lure, Zone::Battlefield);
    for id in [aura, effect] {
        game.state.objects[id as usize].attached_to = Some(bearer);
    }
    let mask = put(&mut game, P, "Hedgewitch's Mask", Zone::Battlefield);
    let tools = put(&mut game, P, "Thieves' Tools", Zone::Battlefield);
    for id in [mask, tools] {
        assert!(game.attach_equipment(game.object_ref(id), bearer));
    }
    combat(&mut game, &[attacker]);
    let check = |game: &Game, allowed: bool| {
        let menu = game.legal_actions();
        assert_eq!(menu.contains(&block(blocker, attacker)), allowed);
        assert_eq!(menu.contains(&Action::FinishBlockers), !allowed);
    };
    // The solo Aura still excludes blocks at power five. Removing its
    // abilities leaves the Equipment restrictions in place.
    let mut small = game.clone();
    game.add_counter(attacker, CounterKind::PlusOne, 2);
    check(&game, false);
    for state in [&mut small, &mut game] {
        state.remove_abilities_exact(
            &[state.object_ref(aura)],
            source,
            Q,
            AnimationDuration::EndOfTurn,
        );
    }
    check(&small, false);
    assert_eq!(small.stats(attacker).power, 3);
    small.add_counter(attacker, CounterKind::PlusOne, 1);
    check(&small, true);
    check(&game, true);
    // The Mask excludes exactly this blocker at power four. Losing its
    // abilities also drops the bearer to four, still above the Tools.
    game.add_counter(blocker, CounterKind::PlusOne, 1);
    check(&game, false);
    let masked = game.snapshot();
    game.remove_abilities_exact(
        &[game.object_ref(mask)],
        source,
        Q,
        AnimationDuration::EndOfTurn,
    );
    assert_eq!(game.stats(attacker).power, 4);
    check(&game, true);
    branch(&mut game, block(blocker, attacker));
    branch(&mut game, Action::FinishBlockers);
    game.restore(&masked).unwrap();
    Game::take_live_attachment_rule_rows();
    Game::take_static_block_rule_rows();
    check(&game, false);
    // Both Auras and both Equipment belong to the same immutable visit.
    assert_eq!(Game::take_static_block_rule_rows(), 4);
    assert_eq!(Game::take_live_attachment_rule_rows(), 0);
}

const INTIMIDATE_AURA: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachedIntimidate],
    }],
    ..LURE
};

#[test]
fn attached_intimidate_tracks_both_ability_layers_and_live_colors() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &INTIMIDATE_AURA)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let source = spawn(&mut game, Q, aura, Zone::Battlefield);
    let provider = game.object_ref(source);
    game.reattach_battlefield_aura(provider, game.object_ref(first));
    combat(&mut game, &[first, second]);
    reject(&mut game, block(red, first));
    for allowed in [
        block(green, first),
        block(artifact, first),
        block(red, second),
    ] {
        branch(&mut game.clone(), allowed);
    }
    game.set_color_effects(&[first], colors::RED, AnimationDuration::EndOfTurn);
    reject(&mut game, block(green, first));
    branch(&mut game.clone(), block(red, first));
    let before = game.snapshot();
    for card in [first, source] {
        game.remove_abilities_exact(
            &[game.object_ref(card)],
            game.object_ref(red),
            Q,
            AnimationDuration::EndOfTurn,
        );
        branch(&mut game, block(green, first));
        game.restore(&before).unwrap();
    }
    game.remove_abilities_exact(
        &[game.object_ref(second)],
        game.object_ref(red),
        Q,
        AnimationDuration::EndOfTurn,
    );
    game.reattach_battlefield_aura(provider, game.object_ref(second));
    reject(&mut game, block(red, second));
    branch(&mut game, block(green, first));
}

#[test]
fn intimidate_attachments_are_indexed_once_even_on_a_single_bearer() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &INTIMIDATE_AURA)]);
    for (count, width) in [(40, 40), (40, 171), (171, 40), (171, 171)] {
        let mut game = scenario(P);
        let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let bodies: Vec<_> = (0..width)
            .map(|_| put(&mut game, P, "Grizzly Bears", Zone::Battlefield))
            .collect();
        for index in 0..count {
            let source = spawn(&mut game, Q, aura, Zone::Battlefield);
            let target = bodies[if index < count / 2 { 0 } else { index % width }];
            game.state.objects[source as usize].attached_to = Some(game.object_ref(target));
        }
        for stripped in [false, true] {
            if stripped {
                game.remove_abilities_exact(
                    &[game.object_ref(bodies[0])],
                    game.object_ref(red),
                    Q,
                    AnimationDuration::EndOfTurn,
                );
            }
            Game::take_static_block_rule_rows();
            Game::take_block_pair_checks();
            Game::limit_next_legality_check(300 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    for (index, &attacker) in bodies.iter().enumerate() {
                        let evades = if index == 0 {
                            !stripped
                        } else {
                            (count / 2..count).any(|i| i % width == index)
                        };
                        assert_eq!(game.can_block_pair(red, attacker), !evades);
                        assert!(game.can_block_pair(green, attacker));
                    }
                });
            })
            .expect("each combat visit shares the layer and grant queries");
            assert_eq!(Game::take_block_pair_checks(), 2 * width);
            assert_eq!(Game::take_static_block_rule_rows(), count);
        }
    }
}

fn linked_aura_enlist_work(count: usize, deferred: bool, keyword_providers: usize) -> usize {
    let mut game = scenario(P);
    // A deferred tap needs a real alternate host. The first legal host
    // belongs to the opponent and the unrelated prefix grows too.
    if deferred {
        for _ in 0..count {
            put(&mut game, Q, "Forest", Zone::Battlefield);
        }
        put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    }
    let name = if deferred {
        "Hill Giant"
    } else {
        "Raging Goblin"
    };
    let bearer = put(&mut game, P, name, Zone::Battlefield);
    let aura = if deferred { "Hammerhand" } else { "Pacifism" };
    for _ in 0..count {
        let id = put(&mut game, P, aura, Zone::Battlefield);
        game.state.objects[id as usize].attached_to = Some(game.object_ref(bearer));
    }
    let prison = put(&mut game, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut game, prison, None);
    settle(&mut game);
    if deferred {
        assert!(game.on_battlefield(bearer));
        game.state.objects[bearer as usize].summoning_sick = true;
        assert_eq!(game.state.exile_links.len(), count);
    } else {
        // The first host is beyond every exiled Aura.
        assert_eq!(game.object_view(bearer).zone, Zone::Exile);
        assert_eq!(game.state.exile_links.len(), count + 1);
    }
    for _ in 0..keyword_providers {
        put(&mut game, Q, "Goblin Warchief", Zone::Battlefield);
    }
    let serpent = put(&mut game, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut game, P, "Benalish Faithbonder", Zone::Battlefield);
    begin(&mut game);
    for card in [serpent, attacker] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    let proposal = Action::ChooseEnlist {
        contributor: Some(game.object_ref(bearer)),
    };
    let accepts =
        || game.check_work(|| game.visit_requested_actions(Some(&proposal), |a| a == proposal));
    assert_eq!(accepts(), Some(true));
    let (mut low, mut high) = (0, 1 << 22);
    while low < high {
        let mid = (low + high) / 2;
        Game::limit_next_legality_check(mid);
        if accepts() == Some(true) {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    low
}

#[test]
fn enlist_shares_the_host_check_for_auras_released_together() {
    for deferred in [false, true] {
        let small = linked_aura_enlist_work(40, deferred, 0);
        let large = linked_aura_enlist_work(171, deferred, 0);
        assert!(
            large <= 5 * small,
            "deferred={deferred}, enlist work grew {small} → {large}"
        );
    }
}

#[test]
fn enlist_tries_the_waiting_host_before_scanning_all_keyword_providers() {
    // Every Warchief is both a legal host and a keyword provider. Reading
    // every host's protection before the proposed bearer multiplies the
    // number of recipients by the number of providers.
    let small = linked_aura_enlist_work(1, true, 40);
    let large = linked_aura_enlist_work(1, true, 171);
    assert!(large <= 5 * small, "enlist work grew {small} → {large}");
}
