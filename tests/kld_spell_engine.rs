//! Kaladesh exact stack targets and damage-prevention choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const fn one(rule: TargetRule) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(rule))
}

const CAPTURE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Opponent,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::TargetCount {
                filter: &CastFilter::Any,
                count: 1,
            },
            ordinal: None,
        },
        &[Instruction::ChangeSingleCastSpellTargetToAttached],
    )],
    ..CardRules::EMPTY
};

const COLORLESS_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ColorlessSpell), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::ChangeTargetSpellTargets],
    ),
    ..CardRules::EMPTY
};

const TWO_HITS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::CREATURE,
            min: 2,
            max: 2,
        }),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
    ),
    ..CardRules::EMPTY
};

const SOURCE_SHIELD: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 2,
            }),
            Instruction::PreventChosenSourceDamageToControllerThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};

const DAMAGE_DEALER: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility {
        targets: one(TargetRule::Any),
        ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::damage(2)])
    }],
    ..CardRules::EMPTY
};

const PLAYER_FOG: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatDamageToPlayersThisTurn],
    ),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn branch(game: &mut Game, action: Action) {
    let original = game.snapshot();
    let mut indexed = game.clone();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&original).unwrap();
    assert_eq!(indexed.snapshot(), original);
}

fn activate(game: &mut Game, source: CardId, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn capture_changes_the_exact_opposing_spells_target_before_priority() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &CAPTURE)]);
    let mut game = scenario(P);
    let enchanted = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let offered = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let aura = spawn(&mut game, P, aura, Zone::Hand);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(enchanted)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(enchanted))
    );
    act(&mut game, Action::Pass);
    cast(&mut game, shot, Some(Target::Card(offered)));
    assert_eq!(game.observe(P).stack.len(), 2);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(
        game.observe(P).stack[0].targets[0].object,
        Some(game.object_ref(enchanted))
    );
    settle(&mut game);
    assert_eq!(game.object_view(enchanted).damage, 2);
    assert_eq!(game.object_view(offered).damage, 0);
}

#[test]
fn colorless_counter_distinguishes_effective_color_from_spell_type() {
    let proxy = Card::from_name("Counterspell").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &COLORLESS_COUNTER)]);
    let mut game = scenario(P);
    let counter = spawn(&mut game, Q, proxy, Zone::Hand);
    let colored = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let uncolored = put(&mut game, P, "Mind Stone", Zone::Hand);

    let mut wrong = game.clone();
    cast(&mut wrong, colored, None);
    act(&mut wrong, Action::Pass);
    reject(&mut wrong, Action::AnnounceCast { card: counter });

    cast(&mut game, uncolored, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(uncolored)));
    settle(&mut game);
    assert_eq!(game.object_view(uncolored).zone, Zone::Graveyard);
}

#[test]
fn a_bound_spell_retarget_can_keep_its_originals_or_change_one_of_two_targets() {
    let dealer = Card::from_name("Shock").unwrap();
    let retarget = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(dealer, &TWO_HITS), (retarget, &REDIRECT)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let third = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let dealer = spawn(&mut game, P, dealer, Zone::Hand);
    let redirect = spawn(&mut game, Q, retarget, Zone::Hand);
    announce(
        &mut game,
        dealer,
        &[Target::Card(first), Target::Card(second)],
    );
    act(&mut game, Action::Pass);
    cast(&mut game, redirect, Some(Target::Spell(dealer)));
    passes(&mut game);
    assert!(matches!(game.state.pending, Pending::Retarget { .. }));
    assert_eq!(game.actor(), Some(Q));

    let mut unchanged = game.clone();
    branch(&mut unchanged, Action::FinishStackTargets);
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(first).zone, Zone::Graveyard);
    assert_eq!(unchanged.object_view(second).zone, Zone::Graveyard);
    assert_eq!(unchanged.object_view(third).zone, Zone::Battlefield);

    reject(
        &mut game,
        Action::SetStackTarget {
            index: 2,
            target: Target::Card(third),
        },
    );
    branch(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(third),
        },
    );
    branch(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.object_view(third).zone, Zone::Graveyard);
}

#[test]
fn retargeting_a_counterspell_cannot_make_it_target_itself() {
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(redirect, &REDIRECT)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Shock", Zone::Hand);
    let second = put(&mut game, P, "Consider", Zone::Hand);
    let counter = put(&mut game, Q, "Counterspell", Zone::Hand);
    let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
    cast(&mut game, first, Some(Target::Player(Q)));
    cast(&mut game, second, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(first)));
    cast(&mut game, redirect, Some(Target::Spell(counter)));
    passes(&mut game);
    reject(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Spell(counter),
        },
    );
    branch(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Spell(second),
        },
    );
    branch(&mut game, Action::FinishStackTargets);
    passes(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Stack);
}

#[test]
fn a_wide_bound_retarget_walks_one_live_candidate_group() {
    const WIDE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 1,
                max: 48,
            }),
            &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
        ),
        ..CardRules::EMPTY
    };
    const WIPE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DestroyCreaturesWithPowerAtMost(2)],
        ),
        ..CardRules::EMPTY
    };
    let deal = Card::from_name("Shock").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let wipe = Card::from_name("Disfigure").unwrap();
    let _rules = fixture_rules::activate(&[(deal, &WIDE), (redirect, &REDIRECT), (wipe, &WIPE)]);
    for width in [16, 48] {
        let mut game = scenario(P);
        let deal = spawn(&mut game, P, deal, Zone::Hand);
        let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
        let wipe = spawn(&mut game, Q, wipe, Zone::Hand);
        let targets: Vec<_> = (0..width)
            .map(|_| Target::Card(put(&mut game, P, "Grizzly Bears", Zone::Battlefield)))
            .collect();
        for _ in 0..width {
            put(&mut game, P, "Forest", Zone::Battlefield);
        }
        announce(&mut game, deal, &targets);
        act(&mut game, Action::Pass);
        cast(&mut game, redirect, Some(Target::Spell(deal)));
        cast(&mut game, wipe, None);
        passes(&mut game);
        passes(&mut game);
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        Game::take_target_walks();
        let menu = game.legal_actions();
        assert!(menu.contains(&Action::FinishStackTargets));
        assert!(
            !menu
                .iter()
                .any(|a| matches!(a, Action::SetStackTarget { .. }))
        );
        assert_eq!(
            Game::take_target_walks(),
            1,
            "candidate walks for {width} slots"
        );
        branch(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.object_view(deal).zone, Zone::Graveyard);
    }
}

#[test]
fn final_retarget_checks_one_wide_power_budget_per_side() {
    const BUDGET: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::TotalPowerAtMost(2),
                },
                min: 1,
                max: 64,
            }),
            &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
        ),
        ..CardRules::EMPTY
    };
    let deal = Card::from_name("Shock").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(deal, &BUDGET), (redirect, &REDIRECT)]);
    let mut game = scenario(P);
    let deal = spawn(&mut game, P, deal, Zone::Hand);
    let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
    let targets: Vec<_> = (0..64)
        .map(|_| Target::Card(put(&mut game, P, "Tasseled Dromedary", Zone::Battlefield)))
        .collect();
    let valid = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let invalid = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    announce(&mut game, deal, &targets);
    act(&mut game, Action::Pass);
    cast(&mut game, redirect, Some(Target::Spell(deal)));
    passes(&mut game);

    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(invalid),
        },
    );
    reject(&mut game, Action::FinishStackTargets);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(valid),
        },
    );
    Game::limit_next_legality_check(4_096);
    assert_eq!(game.apply(Q, Action::FinishStackTargets), Ok(()));
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
    assert_eq!(game.object_view(invalid).damage, 0);
}

#[test]
fn chosen_source_shield_prevents_repeated_hits_to_its_recipient_this_turn() {
    let proxy = Card::from_name("Glorious Anthem").unwrap();
    let dealer = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &SOURCE_SHIELD), (dealer, &DAMAGE_DEALER)]);
    let mut game = scenario(P);
    let enchantment = spawn(&mut game, P, proxy, Zone::Battlefield);
    let source = spawn(&mut game, P, dealer, Zone::Battlefield);
    let other = spawn(&mut game, P, dealer, Zone::Battlefield);
    let recipient = spawn(&mut game, P, dealer, Zone::Battlefield);
    let source = game.object_ref(source);
    game.state.players[P.index()].add_player_counter(PlayerCounterKind::Energy, 2);
    activate(&mut game, enchantment, None);
    passes(&mut game);
    assert!(
        game.observe(P)
            .damage_source_choice
            .unwrap()
            .candidates
            .contains(&source)
    );
    assert!(game.observe(Q).damage_source_choice.is_none());
    branch(&mut game, Action::ChooseDamageSource { source });
    settle(&mut game);

    for _ in 0..2 {
        activate(&mut game, source.card, Some(Target::Player(P)));
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, 20);
    }
    activate(&mut game, source.card, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(game.object_view(recipient).damage, 2);
    activate(&mut game, source.card, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    activate(&mut game, other, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn player_combat_fog_keeps_combat_damage_to_creatures() {
    let proxy = Card::from_name("Fog").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &PLAYER_FOG)]);
    let mut game = scenario(P);
    let blocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let unblocked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, P, proxy, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: blocked });
    act(&mut game, Action::Attack { card: unblocked });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: blocked,
        },
    );
    act(&mut game, Action::FinishBlockers);
    for _ in 0..8 {
        if game.state.step == Step::EndCombat {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::EndCombat);
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(blocked).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn confirming_an_unchanged_wide_spell_does_not_rescan_its_target_set_per_slot() {
    const MANY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 1,
                max: 80,
            }),
            &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1))],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Shock").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &MANY), (redirect, &REDIRECT)]);
    let measure = |width| {
        let mut game = scenario(P);
        let spell = spawn(&mut game, P, spell, Zone::Hand);
        let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
        let targets: Vec<_> = (0..width)
            .map(|_| Target::Card(put(&mut game, P, "Hill Giant", Zone::Battlefield)))
            .collect();
        announce(&mut game, spell, &targets);
        act(&mut game, Action::Pass);
        cast(&mut game, redirect, Some(Target::Spell(spell)));
        passes(&mut game);
        assert_eq!(game.decision_kind(), Some(DecisionKind::Retarget));
        Game::take_relation_reads();
        act(&mut game, Action::FinishStackTargets);
        let reads = Game::take_relation_reads();
        let spell = game.state.stack.last().unwrap();
        assert_eq!(
            spell
                .targets
                .iter()
                .map(|bound| bound.target)
                .collect::<Vec<_>>(),
            targets
        );
        reads
    };
    let narrow = measure(12);
    let wide = measure(48);
    assert!(
        wide <= narrow * 4 + 64,
        "retarget acquisition reads grew {narrow} to {wide}"
    );
}

#[test]
fn new_retarget_bindings_skip_unrelated_attached_observers() {
    const MANY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 1,
                max: 64,
            }),
            &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1))],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Shock").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &MANY), (redirect, &REDIRECT)]);
    let measure = |width, observers, relevant| {
        let mut game = scenario(P);
        let existing: Vec<_> = (0..width)
            .map(|_| Target::Card(put(&mut game, Q, "Grizzly Bears", Zone::Battlefield)))
            .collect();
        let new: Vec<_> = (0..width)
            .map(|_| put(&mut game, Q, "Grizzly Bears", Zone::Battlefield))
            .collect();
        for i in 0..observers {
            let recipient = if relevant && i == 0 {
                new[0]
            } else {
                put(&mut game, Q, "Grizzly Bears", Zone::Battlefield)
            };
            let aura = put(&mut game, Q, "Spinal Graft", Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(game.object_ref(recipient));
        }
        let spell = spawn(&mut game, P, spell, Zone::Hand);
        let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
        announce(&mut game, spell, &existing);
        act(&mut game, Action::Pass);
        cast(&mut game, redirect, Some(Target::Spell(spell)));
        passes(&mut game);
        for (index, &id) in new.iter().enumerate() {
            act(
                &mut game,
                Action::SetStackTarget {
                    index: index as u32,
                    target: Target::Card(id),
                },
            );
        }
        Game::take_relation_reads();
        act(&mut game, Action::FinishStackTargets);
        let reads = Game::take_relation_reads();
        let stack = &game.state.stack;
        assert_eq!(stack.len(), if relevant { 2 } else { 1 });
        assert_eq!(
            stack[0]
                .targets
                .iter()
                .map(|bound| bound.target)
                .collect::<Vec<_>>(),
            new.iter().copied().map(Target::Card).collect::<Vec<_>>(),
        );
        if relevant {
            settle(&mut game);
            assert_eq!(game.object_view(new[0]).zone, Zone::Graveyard);
            assert_eq!(game.object_view(new[1]).damage, 1);
        }
        reads
    };
    let narrow = measure(8, 12, false);
    let more_targets = measure(32, 12, false);
    let more_observers = measure(8, 48, false);
    let wide = measure(32, 48, false);
    eprintln!(
        "retarget observer reads for (8,12), (32,12), (8,48), (32,48): {narrow}, {more_targets}, {more_observers}, {wide}"
    );
    assert!(
        wide <= more_targets + more_observers + 64,
        "retarget observer reads with targets/observers scaled separately: {narrow}, {more_targets}, {more_observers}, {wide}"
    );
    measure(8, 12, true);
}

#[test]
fn simultaneous_damage_skips_shields_for_other_sources_and_recipients() {
    const NEXT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextSourceDamageToController { color: None }],
        ),
        ..CardRules::EMPTY
    };
    let proxy = Card::from_name("Glorious Anthem").unwrap();
    let next = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &SOURCE_SHIELD), (next, &NEXT)]);
    let measure = |width, shields, with_match| {
        let mut game = scenario(P);
        let protection = spawn(&mut game, P, proxy, Zone::Battlefield);
        game.state.players[P.index()].add_player_counter(
            PlayerCounterKind::Energy,
            2 * u64::try_from(shields).unwrap(),
        );
        for _ in 0..shields {
            let unrelated = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
            let source = game.object_ref(unrelated);
            activate(&mut game, protection, None);
            passes(&mut game);
            act(&mut game, Action::ChooseDamageSource { source });
        }
        let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let shield = spawn(&mut game, P, next, Zone::Hand);
        cast(&mut game, shield, None);
        passes(&mut game);
        let source = game.object_ref(dealer);
        act(&mut game, Action::ChooseDamageSource { source });

        let cards: Vec<_> = (0..width)
            .map(|_| put(&mut game, P, "Hill Giant", Zone::Battlefield))
            .collect();
        let source = game.damage_source(dealer);
        let hit = |target| DamageEvent {
            source,
            target,
            amount: 1,
            combat: false,
            preventable: true,
        };
        let mut events = cards
            .iter()
            .copied()
            .map(Target::Card)
            .map(hit)
            .collect::<Vec<_>>();
        if with_match {
            // Put the one live candidate last, so the no-candidate prefix must
            // be checked before the replacement batch processes that prefix.
            events.push(hit(Target::Player(P)));
        }
        Game::take_relation_reads();
        Game::take_damage_batch_key_comparisons();
        game.apply_damage_batch(&events);
        assert!(!game.advance_replacements(false));
        let reads = Game::take_relation_reads();
        let comparisons = Game::take_damage_batch_key_comparisons();
        let hits = events.len();
        eprintln!(
            "staging {hits} hits, {shields} unrelated shields, with_match={with_match}: {comparisons} key comparisons",
        );
        if with_match {
            assert!(
                (1..=12 * hits).contains(&comparisons),
                "staging {hits} exact damage hits made {comparisons} key comparisons",
            );
        } else {
            assert_eq!(comparisons, 0, "unstaged damage must not combine hits");
        }

        assert!(cards.iter().all(|&card| game.object_view(card).damage == 1));
        assert_eq!(game.state.players[P.index()].life, 20);
        assert_eq!(
            game.chosen_source_shields().unwrap().len(),
            shields as usize + usize::from(!with_match)
        );
        game.apply_damage_batch(&[hit(Target::Player(P))]);
        assert!(!game.advance_replacements(false));
        assert_eq!(
            game.state.players[P.index()].life,
            if with_match { 19 } else { 20 }
        );
        reads
    };
    let measurements = [false, true].map(|with_match| {
        let narrow = measure(12, 6, with_match);
        let more_hits = measure(36, 6, with_match);
        let more_shields = measure(12, 18, with_match);
        let wide = measure(36, 18, with_match);
        eprintln!(
            "shield reads with_match={with_match}: {narrow}, {more_hits}, {more_shields}, {wide}"
        );
        (with_match, narrow, more_hits, more_shields, wide)
    });
    for (with_match, narrow, more_hits, more_shields, wide) in measurements {
        assert!(
            wide <= more_hits + more_shields + 48,
            "chosen-source shield reads with hits and shields scaled separately and with_match={with_match}: {narrow}, {more_hits}, {more_shields}, {wide}"
        );
    }
}

#[test]
fn wide_retarget_only_visits_observers_matching_the_exact_target_facts() {
    const MANY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 1,
                max: 64,
            }),
            &[],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Shock").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &MANY), (redirect, &REDIRECT)]);
    let measure = |width, observers, provider, target_side, positive| {
        let mut game = scenario(P);
        let opponents = target_side == Q;
        let counter_observer = provider == "Swarm Shambler";
        let existing: Vec<_> = (0..width)
            .map(|_| {
                Target::Card(put(
                    &mut game,
                    target_side,
                    "Grizzly Bears",
                    Zone::Battlefield,
                ))
            })
            .collect();
        let new: Vec<_> = (0..width)
            .map(|index| {
                let name = if positive && index == 0 && !counter_observer {
                    "Lunarch Veteran"
                } else {
                    "Grizzly Bears"
                };
                let target = put(&mut game, target_side, name, Zone::Battlefield);
                if counter_observer {
                    let kind = if !opponents || (positive && index == 0) {
                        CounterKind::PlusOne
                    } else {
                        CounterKind::Stun
                    };
                    game.add_counter(target, kind, 1);
                }
                target
            })
            .collect();
        let mut observer_id = None;
        for _ in 0..observers {
            let id = put(&mut game, target_side, provider, Zone::Battlefield);
            if counter_observer {
                game.add_counter(id, CounterKind::PlusOne, 1);
            }
            observer_id = Some(id);
        }

        let spell = spawn(&mut game, P, spell, Zone::Hand);
        let redirect = spawn(&mut game, Q, redirect, Zone::Hand);
        announce(&mut game, spell, &existing);
        act(&mut game, Action::Pass);
        cast(&mut game, redirect, Some(Target::Spell(spell)));
        passes(&mut game);
        for (index, &id) in new.iter().enumerate() {
            act(
                &mut game,
                Action::SetStackTarget {
                    index: index as u32,
                    target: Target::Card(id),
                },
            );
        }
        Game::take_relation_reads();
        act(&mut game, Action::FinishStackTargets);
        let reads = Game::take_relation_reads();
        let stack = &game.state.stack;
        assert_eq!(stack.len(), if positive { 2 } else { 1 });
        assert_eq!(
            stack[0]
                .targets
                .iter()
                .map(|bound| bound.target)
                .collect::<Vec<_>>(),
            new.iter().copied().map(Target::Card).collect::<Vec<_>>(),
        );
        if positive {
            assert_eq!(stack[1].source.unwrap().id, observer_id.unwrap());
            if !counter_observer {
                assert_eq!(stack[1].entering_object, Some(game.object_ref(new[0])));
            }
            settle(&mut game);
            if counter_observer {
                assert_eq!(game.controlled_token_ids(target_side).count(), 1);
            } else {
                assert_eq!(game.object_view(new[0]).toughness, 3);
            }
        }
        reads
    };

    let measurements = [
        ("Swarm Shambler", Q),
        ("Swarm Shambler", P),
        ("Daru Spiritualist", Q),
    ]
    .map(|(provider, side)| {
        let reads = [(8, 12), (32, 12), (8, 48), (32, 48)]
            .map(|(width, observers)| measure(width, observers, provider, side, false));
        eprintln!("{provider} on {side:?} retarget observer reads: {reads:?}");
        (provider, side, reads)
    });
    measure(8, 1, "Swarm Shambler", Q, true);
    measure(8, 1, "Daru Spiritualist", Q, true);
    for (provider, side, reads) in measurements {
        assert!(
            reads[3] <= reads[1] + reads[2] + 64,
            "{provider} on {side:?} scales as a target-by-observer product: {reads:?}"
        );
    }
}

#[test]
fn staged_damage_combines_only_exact_positive_hits_in_first_occurrence_order() {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::PLAYER),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(20),
            }],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SHIELD)]);
    let mut game = scenario(P);
    let shield = spawn(&mut game, P, spell, Zone::Hand);
    cast(&mut game, shield, Some(Target::Player(P)));
    settle(&mut game);

    let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let hit = DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Player(P),
        amount: 1,
        combat: false,
        preventable: true,
    };
    let mut changed_facts = DamageEvent { amount: 2, ..hit };
    changed_facts.source.facts.power += 1;
    let combat = DamageEvent {
        amount: 3,
        combat: true,
        ..hit
    };
    let unpreventable = DamageEvent {
        amount: 4,
        preventable: false,
        ..hit
    };
    game.apply_damage_batch(&[
        DamageEvent {
            target: Target::Player(Q),
            ..hit
        },
        DamageEvent { amount: 0, ..hit },
        DamageEvent { amount: -1, ..hit },
        hit,
        changed_facts,
        combat,
        unpreventable,
        DamageEvent { amount: 5, ..hit },
    ]);
    assert!(game.advance_replacements(false));
    assert_eq!(game.actor(), Some(P));
    let other = game.observe(Q);
    assert!(
        other
            .actions
            .iter()
            .all(|action| !matches!(action, Action::ChooseDamageEvent { .. }))
    );
    let rows = game
        .observe(P)
        .replacement_choice
        .unwrap()
        .damage_event_order;
    assert_eq!(other.replacement_choice.unwrap().damage_event_order, rows);
    assert_eq!(
        rows.into_iter()
            .map(|row| (row.index, row.event))
            .collect::<Vec<_>>(),
        [
            (2, DamageEvent { amount: 6, ..hit }),
            (3, changed_facts),
            (4, combat),
            (5, unpreventable),
        ],
    );
    for _ in 0..4 {
        let Some(view) = game.observe(P).replacement_choice else {
            break;
        };
        let first = view.damage_event_order.first().unwrap();
        branch(&mut game, Action::ChooseDamageEvent { index: first.index });
    }
    assert!(game.state.replacements.is_none());
    assert_eq!(game.state.players[P.index()].life, 16);
    assert_eq!(game.state.players[Q.index()].life, 19);
}

const NONHUMAN_PREVENTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventNonhumanSourceDamageThisTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn nonhuman_prevention_matches_damage_sources_of_both_players_through_cleanup() {
    let spell = Card::from_name("Fog").unwrap();
    let human = Card::from_name("Fencing Ace").unwrap();
    let goblin = Card::from_name("Goblin Piker").unwrap();
    const CHANGELING_DEALER: CardRules = CardRules {
        keywords: Keywords::CHANGELING,
        ..DAMAGE_DEALER
    };
    let changeling = Card::from_name("Universal Automaton").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &NONHUMAN_PREVENTION),
        (human, &DAMAGE_DEALER),
        (goblin, &DAMAGE_DEALER),
        (changeling, &CHANGELING_DEALER),
    ]);
    let mut game = scenario(P);
    let prevention = spawn(&mut game, P, spell, Zone::Hand);
    let human_source = spawn(&mut game, P, human, Zone::Battlefield);
    let nonhuman_source = spawn(&mut game, P, goblin, Zone::Battlefield);
    let changeling_source = spawn(&mut game, Q, changeling, Zone::Battlefield);
    let human_recipient = spawn(&mut game, Q, human, Zone::Battlefield);
    let opponent_damage = put(&mut game, Q, "Shock", Zone::Hand);
    let after_cleanup = put(&mut game, Q, "Shock", Zone::Hand);
    let mountain = put(&mut game, Q, "Mountain", Zone::Battlefield);

    cast(&mut game, prevention, None);
    settle(&mut game);
    activate(
        &mut game,
        nonhuman_source,
        Some(Target::Card(human_recipient)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(human_recipient).damage, 0);
    activate(&mut game, nonhuman_source, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 20);
    activate(&mut game, human_source, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);

    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, opponent_damage, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    if game.actor() == Some(P) {
        act(&mut game, Action::Pass);
    }
    activate(&mut game, changeling_source, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);

    for _ in 0..24 {
        if game.state.active == Q && game.state.step == Step::Upkeep {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::FinishAttackers)
        });
    }
    assert_eq!((game.state.active, game.state.step), (Q, Step::Upkeep));
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, after_cleanup, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 16);
}

#[test]
fn human_damage_skips_the_nonhuman_shield_cohort() {
    let spell = Card::from_name("Fog").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &NONHUMAN_PREVENTION)]);
    let measure = |hits, shields| {
        let mut game = scenario(P);
        game.state.players[P.index()].mana = [96; 6];
        for _ in 0..shields {
            let protection = spawn(&mut game, P, spell, Zone::Hand);
            cast(&mut game, protection, None);
            settle(&mut game);
        }
        assert_eq!(game.observe(P).creature_damage_shields.len(), shields);
        let creatures = (0..hits)
            .map(|_| put(&mut game, Q, "Hill Giant", Zone::Battlefield))
            .collect::<Vec<_>>();
        let human = put(&mut game, P, "Fencing Ace", Zone::Battlefield);
        let source = game.damage_source(human);
        let damage = creatures
            .iter()
            .map(|&target| DamageEvent {
                source,
                target: Target::Card(target),
                amount: 1,
                combat: false,
                preventable: true,
            })
            .collect::<Vec<_>>();

        Game::take_relation_reads();
        game.apply_damage_batch(&damage);
        assert!(!game.advance_replacements(false));
        let reads = Game::take_relation_reads();
        assert!(
            creatures
                .iter()
                .all(|&card| game.object_view(card).damage == 1)
        );
        assert!(
            reads < 2 * hits + 48,
            "{hits} Human hits and {shields} shields read {reads} rows"
        );
        reads
    };
    let narrow = measure(12, 8);
    let more_hits = measure(48, 8);
    let more_shields = measure(12, 48);
    let wide = measure(48, 48);
    eprintln!(
        "non-Human shield reads across Human hits: {narrow}, {more_hits}, {more_shields}, {wide}"
    );
    assert!(wide <= more_hits + more_shields + 48);
}

const EQUIPMENT_AID: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastTiming(CastFilter::Subtype("Aura")),
            StaticAbilityFragment::CastTiming(CastFilter::Subtype("Equipment")),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Equipment"])),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::may_if(OptionalCondition::EnteringEquipmentCanAttachToTarget, 1),
            Instruction::AttachEnteringEquipmentToTarget,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn aid_targets_a_creature_for_the_exact_entering_equipment_at_off_turn_priority() {
    let aid = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(aid, &EQUIPMENT_AID)]);
    let mut game = scenario(Q);
    spawn(&mut game, P, aid, Zone::Battlefield);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let equipment = put(&mut game, P, "Short Sword", Zone::Hand);
    let old = put(&mut game, P, "Bone Saw", Zone::Battlefield);
    let other_artifact = put(&mut game, P, "Mind Stone", Zone::Hand);
    let aura = put(&mut game, P, "Pacifism", Zone::Hand);
    let removal = put(&mut game, Q, "Naturalize", Zone::Hand);

    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::AnnounceCast {
            card: other_artifact,
        },
    );
    cast(&mut game, aura, Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    if game.actor() == Some(Q) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, equipment, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut stale = game.clone();
    if stale.actor() == Some(P) {
        act(&mut stale, Action::Pass);
    }
    cast(&mut stale, removal, Some(Target::Card(equipment)));
    passes(&mut stale);
    passes(&mut stale);
    passes(&mut game);
    let mut decline = game.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.objects[equipment as usize].attached_to, None);
    branch(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.state.objects[equipment as usize].attached_to,
        Some(game.object_ref(recipient))
    );
    assert_eq!(game.state.objects[old as usize].attached_to, None);
    assert_eq!(stale.state.pending, Pending::Priority);
    assert_eq!(stale.object_view(equipment).zone, Zone::Graveyard);
}

#[test]
fn static_flash_checks_reuse_matching_provider_filters_across_the_off_turn_menu() {
    let proxy = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &EQUIPMENT_AID)]);
    for (spells, providers) in [(8, 8), (48, 8), (8, 48), (48, 48)] {
        let mut game = scenario(Q);
        for _ in 0..providers {
            spawn(&mut game, P, proxy, Zone::Battlefield);
        }
        let mut ordinary = Vec::new();
        for _ in 0..spells {
            ordinary.push(put(&mut game, P, "Mind Stone", Zone::Hand));
        }
        let permitted = put(&mut game, P, "Short Sword", Zone::Hand);
        act(&mut game, Action::Pass);
        Game::take_cast_timing_provider_rows();
        let menu = game.legal_actions();
        let reads = Game::take_cast_timing_provider_rows();
        eprintln!(
            "{spells} nonmatching spells and {providers} Aid providers read {reads} timing rows"
        );
        assert!(reads >= providers && reads <= 3 * providers + 16);
        let cast = menu
            .iter()
            .find(|action| {
                matches!(action,
                    Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == permitted
                )
            })
            .cloned()
            .expect("Equipment cast while the other player is active");
        for card in ordinary {
            assert!(!menu.iter().any(|action| matches!(action,
                Action::AnnounceCast { card: offered } | Action::Cast { card: offered, .. } if *offered == card
            )));
        }
        branch(&mut game, cast);
    }
}

const ATTACKING_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            },
            predicate: &TargetPredicate::Nontoken,
        }),
        program: &[
            Instruction::may(1),
            Instruction::ExileTargetCopyOntoSourceUntilCleanup,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attacking_copy_exiles_an_exact_target_then_returns_it_after_copying() {
    let proxy = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &ATTACKING_COPY)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, proxy, Zone::Battlefield);
    let target = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    let answer = put(&mut game, Q, "Murder", Zone::Hand);
    let swamps = [(); 3].map(|()| put(&mut game, Q, "Swamp", Zone::Battlefield));
    game.add_counter(target, CounterKind::PlusOne, 1);
    let original_target = game.object_ref(target);

    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let mut source_gone = game.clone();
    if source_gone.actor() == Some(P) {
        act(&mut source_gone, Action::Pass);
    }
    for card in swamps {
        act(&mut source_gone, Action::TapMana { card });
    }
    cast(&mut source_gone, answer, Some(Target::Card(source)));
    passes(&mut source_gone);
    passes(&mut source_gone);
    branch(&mut source_gone, Action::ChooseOptional { accept: true });
    assert_eq!(source_gone.object_view(source).zone, Zone::Graveyard);
    assert_eq!(source_gone.object_view(target).zone, Zone::Exile);

    passes(&mut game);
    let mut decline = game.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(target).zone, Zone::Battlefield);
    assert_eq!(decline.object_view(source).card, proxy);

    {
        struct PreventedExile;
        impl Drop for PreventedExile {
            fn drop(&mut self) {
                zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
            }
        }
        let _prevented_exile = PreventedExile;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(original_target)));
        let mut replaced = game.clone();
        branch(&mut replaced, Action::ChooseOptional { accept: true });
        assert_eq!(replaced.object_view(target).zone, Zone::Battlefield);
        assert_eq!(replaced.object_ref(target), original_target);
        assert_eq!(stats(&replaced, source), (2, 2));
        assert!(replaced.keywords(source).contains(Keywords::FLYING));
    }

    branch(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert!(game.object_view(source).attacking);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    assert_eq!(stats(&game, source), (2, 2));
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(game.observe(P).delayed_returns.len(), 1);
    assert_eq!(source_gone.observe(P).delayed_returns.len(), 1);

    for _ in 0..20 {
        if game.state.step == Step::End {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    assert_eq!(game.state.step, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).controller, Q);
    assert_ne!(game.object_ref(target), original_target);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert_eq!(game.object_view(source).card, proxy);
    assert_eq!(stats(&game, source), (0, 3));
}

const SACRIFICE_ATTACKER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeCurrentAttacker,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn targeted_opponent_does_not_sacrifice_a_blocker_to_an_attacking_creature_edict() {
    let edict = Card::from_name("Fog").unwrap();
    let _rules = fixture_rules::activate(&[(edict, &SACRIFICE_ATTACKER)]);
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, P, edict, Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, spell, Some(Target::Player(Q)));
    passes(&mut game);
    assert_eq!(game.decision_kind(), Some(DecisionKind::Priority));
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Battlefield);
    assert_eq!(game.object_view(attacker).zone, Zone::Battlefield);
}

#[test]
fn mill_then_transform_uses_the_actual_colorless_creature_cards_in_own_graveyard() {
    const TRANSFORM_AFTER_MILL: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        activated: &[ActivatedAbility::tap(&[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::If {
                guard: StepGuard::ColorlessCreatureCardInYourGraveyard,
                skip: 1,
            },
            Instruction::TransformSource,
        ])],
        extras: &CardExtras::TRANSFORMING,
        ..CardRules::EMPTY
    };
    let proxy = Card::from_name("Deathbonnet Sprout").unwrap();
    let seraph = Card::from_name("Steel Seraph").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &TRANSFORM_AFTER_MILL)]);
    assert_eq!(seraph.colors(), 0);
    assert_ne!(seraph.color_identity(), 0);

    for (top, replace, transform) in [
        ("Forest", false, false),
        ("Steel Seraph", false, true),
        ("Steel Seraph", true, false),
    ] {
        let mut game = scenario(P);
        let source = spawn(&mut game, P, proxy, Zone::Battlefield);
        put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        put(&mut game, P, "Forest", Zone::Graveyard);
        put(&mut game, Q, "Ornithopter", Zone::Graveyard);
        put(&mut game, P, "Ornithopter", Zone::Exile);
        let below = put(&mut game, P, "Ornithopter", Zone::Library);
        let second = put(&mut game, P, "Island", Zone::Library);
        let first = put(&mut game, P, top, Zone::Library);
        if replace {
            put(&mut game, Q, "Rest in Peace", Zone::Battlefield);
        }

        activate(&mut game, source, None);
        settle(&mut game);
        let destination = if replace {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert_eq!(game.object_view(first).zone, destination);
        assert_eq!(game.object_view(second).zone, destination);
        assert_eq!(game.top_library_card(P), Some(below));
        let expected = if transform {
            "Deathbonnet Hulk"
        } else {
            "Deathbonnet Sprout"
        };
        assert_eq!(
            game.object_view(source).name,
            expected,
            "{top}, replacement={replace}"
        );
        assert!(game.object_view(source).tapped);
    }
}

#[test]
fn targeted_attacker_edict_tracks_combat_entries_departures_and_the_chooser() {
    const REMOVE: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            one(TargetRule::CREATURE),
            &[Instruction::RemoveFromCombat(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let edict = Card::from_name("Fog").unwrap();
    let remove = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(edict, &SACRIFICE_ATTACKER), (remove, &REMOVE)]);
    let mut game = scenario(Q);
    let source = put(&mut game, Q, "Ilharg, the Raze-Boar", Zone::Battlefield);
    let removed = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let arrival = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    let remover = spawn(&mut game, P, remove, Zone::Battlefield);
    let spell = spawn(&mut game, P, edict, Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::Attack { card: removed });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    let object = game.object_ref(arrival);
    act(&mut game, Action::PutHandCreature { object });
    if matches!(game.state.pending, Pending::Mobilize { .. }) {
        act(
            &mut game,
            Action::ChooseMobilizeDefender {
                defender: CombatDefender::Player(P),
            },
        );
    }
    settle(&mut game);
    assert_eq!(game.object_view(arrival).zone, Zone::Battlefield);
    if game.actor() == Some(Q) {
        act(&mut game, Action::Pass);
    }
    activate(&mut game, remover, Some(Target::Card(removed)));
    settle(&mut game);
    if game.actor() == Some(Q) {
        act(&mut game, Action::Pass);
    }

    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, spell, Some(Target::Player(Q)));
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let sacrifice = Action::Sacrifice {
        object: game.object_ref(arrival),
    };
    let checkpoint = game.snapshot();
    assert_eq!(game.apply(P, sacrifice.clone()), Err(Error::WrongActor));
    assert_eq!(game.snapshot(), checkpoint);
    for card in [remover, removed, idle] {
        let object = game.object_ref(card);
        reject(&mut game, Action::Sacrifice { object });
    }
    assert!(game.legal_actions().contains(&Action::Sacrifice {
        object: game.object_ref(source)
    }));
    branch(&mut game, sacrifice);
    settle(&mut game);
    assert_eq!(game.object_view(arrival).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.object_view(removed).zone, Zone::Battlefield);
}
