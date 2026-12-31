//! Rule effects from paid spells, independent of the Spider-Man card definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GLOBAL_CHAPTER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Chapter { number: 1 },
        targets: TargetPlan::NONE,
        program: &[Instruction::RequireAllAttacksUntilNextTurn],
    }],
    ..CardRules::EMPTY
};
const ATTACK_TAX: CardRules = CardRules {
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
const BLOCK_LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap_or_else(|| panic!("unknown test card {name}"))
}

fn chapter(game: &mut Game, player: Player) {
    let saga = put(game, player, "The Last Ronin", Zone::Hand);
    cast(game, saga, None);
    settle(game);
    // The last-chapter Saga is gone. Its resolved combat rule still applies.
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
}

fn walker(game: &mut Game, player: Player) -> ObjectRef {
    let id = put(
        game,
        player,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(id, CounterKind::Loyalty, 6);
    game.object_ref(id)
}

fn advance_to(game: &mut Game, pending: Pending) {
    for _ in 0..72 {
        if game.state.pending == pending {
            return;
        }
        let action = match game.state.pending {
            Pending::Priority => Action::Pass,
            Pending::Blockers => Action::FinishBlockers,
            _ => panic!(
                "unexpected decision before combat: {:?}",
                game.state.pending
            ),
        };
        act(game, action);
    }
    panic!("combat decision did not arrive: {pending:?}");
}

fn finish_combat_choice(game: &mut Game) {
    act(game, Action::FinishAttackers);
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn global_requirement_survives_its_source_applies_to_future_entrants_and_expires() {
    let _rules = fixture_rules::activate(&[(card("The Last Ronin"), &GLOBAL_CHAPTER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut game, player, "Spectral Sailor", Zone::Battlefield);
    let opposing = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let storm = put(&mut game, opponent, "Storm, Windrider", Zone::Battlefield);
    let own_walker = walker(&mut game, player);
    let enemy_walker = walker(&mut game, opponent);
    chapter(&mut game, player);

    let late_haste = put(&mut game, player, "Fanatical Firebrand", Zone::Hand);
    cast(&mut game, late_haste, None);
    settle(&mut game);
    let late_without_haste = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, late_without_haste, None);
    settle(&mut game);

    advance_to(&mut game, Pending::Attackers);
    assert_eq!(
        game.observe(opponent).require_all_attack_until_next_turn,
        Some([1, 0])
    );
    reject(&mut game, Action::FinishAttackers);
    reject(&mut game, Action::Attack { card: flyer });
    reject(
        &mut game,
        Action::Attack {
            card: late_without_haste,
        },
    );

    // Wrong defender is a reversible incremental choice, not a legal final
    // declaration, even if every eligible creature has been selected.
    let mut wrong_defender = game.clone();
    act(
        &mut wrong_defender,
        Action::AttackPlaneswalker {
            card: first,
            defender: enemy_walker,
        },
    );
    act(
        &mut wrong_defender,
        Action::AttackPlaneswalker {
            card: flyer,
            defender: enemy_walker,
        },
    );
    act(&mut wrong_defender, Action::Attack { card: late_haste });
    reject(&mut wrong_defender, Action::FinishAttackers);
    act(&mut wrong_defender, Action::CancelAttackDeclaration);
    assert_eq!(wrong_defender.snapshot(), game.snapshot());

    act(&mut game, Action::Attack { card: first });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: flyer,
            defender: enemy_walker,
        },
    );
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: late_haste });
    finish_combat_choice(&mut game);

    advance_to(&mut game, Pending::Attackers);
    assert_eq!(game.state.active, opponent);
    reject(&mut game, Action::FinishAttackers);
    // The opponent can't attack another player besides the effect's
    // controller in a two-seat game, so an attack on a planeswalker is legal.
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: opposing,
            defender: own_walker,
        },
    );
    act(&mut game, Action::Attack { card: storm });
    finish_combat_choice(&mut game);

    advance_to(&mut game, Pending::Attackers);
    assert_eq!(game.state.active, player);
    assert_eq!(
        game.observe(player).require_all_attack_until_next_turn,
        None
    );
    finish_combat_choice(&mut game);
}

#[test]
fn global_player_attacks_remain_reversible_and_enforced_at_the_pair_limit() {
    let _rules = fixture_rules::activate(&[(card("The Last Ronin"), &GLOBAL_CHAPTER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let defender = walker(&mut game, p.other());
    chapter(&mut game, p);
    let attackers = (0..65)
        .map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    advance_to(&mut game, Pending::Attackers);
    let before = game.snapshot();
    for &card in &attackers[..63] {
        act(&mut game, Action::Attack { card });
    }

    let mut provisional = game.clone();
    let walker_attack = |card| Action::AttackPlaneswalker { card, defender };
    let choice = walker_attack(attackers[63]);
    let index = provisional
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let mut indexed = provisional.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut provisional, choice);
    assert_eq!(indexed.snapshot(), provisional.snapshot());
    act(
        &mut provisional,
        Action::Attack {
            card: attackers[64],
        },
    );
    reject(&mut provisional, Action::FinishAttackers);
    act(&mut provisional, Action::CancelAttackDeclaration);
    assert_eq!(provisional.snapshot(), before);

    // The 65th pair must be checked when it is selected, as only
    // the first 64 provisional defenders are rechecked at completion.
    act(
        &mut game,
        Action::Attack {
            card: attackers[63],
        },
    );
    let last = attackers[64];
    assert!(!game.legal_actions().contains(&walker_attack(last)));
    reject(&mut game, walker_attack(last));
    act(&mut game, Action::Attack { card: last });
    finish_combat_choice(&mut game);
    assert_eq!(game.state.attackers.len(), attackers.len());
}

#[test]
fn attacking_a_player_with_an_optional_tax_is_never_required() {
    let _rules = fixture_rules::activate(&[
        (card("The Last Ronin"), &GLOBAL_CHAPTER),
        (card("Swiftfoot Boots"), &ATTACK_TAX),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
    let defender = walker(&mut game, opponent);
    chapter(&mut game, player);
    advance_to(&mut game, Pending::Attackers);
    for added in [0, 65] {
        let mut branch = game.clone();
        for _ in 0..added {
            put(&mut branch, player, "Forest", Zone::Battlefield);
        }
        // The walker is a free alternative. Adding lands must not
        // turn an attack on the taxed player into a requirement.
        reject(&mut branch, Action::FinishAttackers);
        act(
            &mut branch,
            Action::AttackPlaneswalker {
                card: creature,
                defender,
            },
        );
        finish_combat_choice(&mut branch);
        assert_eq!(
            branch.state.attackers[0].defender,
            Some(CombatDefender::Planeswalker(defender))
        );
    }
}

fn block_locks(game: &Game, viewer: Player) -> Vec<ObjectRef> {
    game.observe(viewer)
        .keyword_effects
        .into_iter()
        .filter(|effect| effect.rules.contains(Keywords::CANT_BLOCK))
        .map(|effect| effect.recipient)
        .collect()
}

fn advance_to_blocks(game: &mut Game, attacker: CardId) {
    advance_to(game, Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    finish_combat_choice(game);
    advance_to(game, Pending::Blockers);
}

#[test]
fn cannot_block_effect_is_owned_ends_at_cleanup_and_does_not_follow_a_blink() {
    let _rules =
        fixture_rules::activate(&[(card("Shock"), &BLOCK_LOCK), (card("Unsummon"), &BLINK)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut parent = scenario(player);
    let attacker = put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut parent, opponent, "Llanowar Elves", Zone::Battlefield);
    let other = put(&mut parent, opponent, "Grizzly Bears", Zone::Battlefield);
    let blink = put(&mut parent, opponent, "Unsummon", Zone::Hand);
    let lock = put(&mut parent, player, "Shock", Zone::Hand);
    let blank = put(&mut parent, player, "Witness Protection", Zone::Hand);
    act(&mut parent, Action::AnnounceCast { card: lock });
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut restored = parent.clone();
    drop(parent);

    let choose_victim = Action::ChooseTarget {
        target: Target::Card(victim),
    };
    let choose_other = Action::ChooseTarget {
        target: Target::Card(other),
    };
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == choose_other)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut raw, choose_victim.clone());
    restored.restore(&saved).unwrap();
    act(&mut restored, choose_victim);
    for branch in [&mut raw, &mut indexed, &mut restored] {
        pay(branch);
        settle(branch);
    }
    assert_eq!(raw.snapshot(), restored.snapshot());
    let old_victim = raw.object_ref(victim);
    assert_eq!(block_locks(&raw, opponent), vec![old_victim]);
    assert_eq!(
        block_locks(&indexed, player),
        vec![indexed.object_ref(other)]
    );

    cast(&mut raw, blank, Some(Target::Card(victim)));
    settle(&mut raw);
    assert!(!raw.printed_abilities_available(victim));
    assert!(raw.keywords(victim).contains(Keywords::CANT_BLOCK));

    act(&mut restored, Action::Pass);
    assert_eq!(restored.actor(), Some(opponent));
    cast(&mut restored, blink, Some(Target::Card(victim)));
    settle(&mut restored);
    assert_ne!(restored.object_ref(victim), old_victim);
    assert!(block_locks(&restored, opponent).is_empty());

    for branch in [&mut raw, &mut indexed, &mut restored] {
        advance_to_blocks(branch, attacker);
    }
    let block_victim = Action::Block {
        blocker: victim,
        attacker,
    };
    let block_other = Action::Block {
        blocker: other,
        attacker,
    };
    reject(&mut raw, block_victim.clone());
    assert!(raw.legal_actions().contains(&block_other));
    reject(&mut indexed, block_other);
    assert!(indexed.legal_actions().contains(&block_victim));
    assert!(restored.legal_actions().contains(&block_victim));
    advance_to(&mut raw, Pending::Attackers);
    assert_eq!(raw.state.active, opponent);
    assert!(block_locks(&raw, opponent).is_empty());
}

const EXACT_DEFENDER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        2,
        TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        &[Instruction::RequireTargetsAttackSourcePlaneswalkerNextTurn],
    )],
    ..CardRules::EMPTY
};

fn require_exact_defender(game: &mut Game, source: ObjectRef, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source.card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

fn advance_to_attackers_for(game: &mut Game, player: Player) {
    for _ in 0..4 {
        advance_to(game, Pending::Attackers);
        if game.actor() == Some(player) {
            return;
        }
        finish_combat_choice(game);
    }
    panic!("expected {player:?} to begin declaring attackers");
}

#[test]
fn exact_walker_requirement_overrides_free_alternatives_without_compelling_a_tax() {
    let _rules = fixture_rules::activate(&[(card("Liliana, Dreadhorde General"), &EXACT_DEFENDER)]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let source = walker(&mut game, owner);
    let other = put(&mut game, owner, "Elspeth, Storm Slayer", Zone::Battlefield);
    game.add_counter(other, CounterKind::Loyalty, 5);
    let other = game.object_ref(other);
    let creature = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);

    let mut declined = game.clone();
    require_exact_defender(&mut declined, source, None);
    advance_to_attackers_for(&mut declined, attacker);
    assert!(
        declined
            .observe(attacker)
            .planeswalker_attack_requirements
            .is_empty()
    );
    finish_combat_choice(&mut declined);

    require_exact_defender(&mut game, source, Some(creature));
    let owned = game.snapshot();
    let player = Action::Attack { card: creature };
    let different_walker = Action::AttackPlaneswalker {
        card: creature,
        defender: other,
    };
    let required_walker = Action::AttackPlaneswalker {
        card: creature,
        defender: source,
    };
    for mode in ["unchanged", "blink", "tax", "large"] {
        game.restore(&owned).unwrap();
        match mode {
            "blink" => {
                game.move_object(source.card, Zone::Exile);
                game.move_object(source.card, Zone::Battlefield);
                game.add_counter(source.card, CounterKind::Loyalty, 6);
                assert_ne!(game.object_ref(source.card), source);
            }
            "tax" => game.tax_attacks_until_next_turn(owner, 2),
            "large" => {
                for _ in 0..65 {
                    put(&mut game, attacker, "Forest", Zone::Battlefield);
                }
            }
            _ => {}
        }
        advance_to_attackers_for(&mut game, attacker);
        if matches!(mode, "blink" | "tax") {
            finish_combat_choice(&mut game);
            continue;
        }
        reject(&mut game, Action::FinishAttackers);
        reject(&mut game, player.clone());
        reject(&mut game, different_walker.clone());
        assert!(
            game.legal_actions()
                .contains(&Action::Attack { card: unrelated })
        );
        let choice = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &required_walker)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        indexed
            .apply_index(attacker, game.revision(), index)
            .unwrap();
        act(&mut raw, required_walker.clone());
        assert_eq!(raw.snapshot(), indexed.snapshot());
        finish_combat_choice(&mut raw);
        assert_eq!(
            raw.state.attackers[0].defender,
            Some(CombatDefender::Planeswalker(source))
        );
        indexed.restore(&choice).unwrap();
        act(&mut indexed, required_walker.clone());
        finish_combat_choice(&mut indexed);
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
}

#[test]
fn exact_walker_requirement_follows_control_before_the_first_declaration() {
    let _rules = fixture_rules::activate(&[(card("Liliana, Dreadhorde General"), &EXACT_DEFENDER)]);
    let original = Player::P0;
    let mut game = scenario(original);
    let source = walker(&mut game, original);
    let creature = put(&mut game, original.other(), "Bear Cub", Zone::Battlefield);
    let creature_ref = game.object_ref(creature);
    require_exact_defender(&mut game, source, Some(creature));

    advance_to_attackers_for(&mut game, original);
    finish_combat_choice(&mut game);
    for _ in 0..72 {
        if game.state.active == original.other() && game.state.step == Step::BeginCombat {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.active, original.other());
    assert_eq!(game.state.step, Step::BeginCombat);
    game.record_control(creature_ref, original, None);
    game.record_control(source, original.other(), None);
    advance_to_attackers_for(&mut game, original.other());
    finish_combat_choice(&mut game);

    advance_to_attackers_for(&mut game, original);
    reject(&mut game, Action::FinishAttackers);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: creature,
            defender: source,
        },
    );
    finish_combat_choice(&mut game);
    advance_to_attackers_for(&mut game, original);
    assert!(
        game.observe(original)
            .planeswalker_attack_requirements
            .is_empty()
    );
    finish_combat_choice(&mut game);
}

#[test]
fn exact_walker_requirements_reserve_the_right_capacity_one_defenders() {
    const LIMIT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledPlaneswalkerAttackLimit],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Elspeth, Storm Slayer"), &EXACT_DEFENDER),
        (card("Swiftfoot Boots"), &LIMIT),
    ]);
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let first = walker(&mut game, owner);
    let second = put(&mut game, owner, "Elspeth, Storm Slayer", Zone::Battlefield);
    game.add_counter(second, CounterKind::Loyalty, 5);
    let second = game.object_ref(second);
    put(&mut game, owner, "Swiftfoot Boots", Zone::Battlefield);
    let left = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let right = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let optional = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    require_exact_defender(&mut game, first, Some(left));
    require_exact_defender(&mut game, second, Some(right));
    advance_to_attackers_for(&mut game, opponent);

    let attack = |card, defender| Action::AttackPlaneswalker { card, defender };
    reject(&mut game, attack(left, second));
    reject(&mut game, attack(optional, first));
    reject(&mut game, attack(optional, second));
    act(&mut game, Action::Attack { card: optional });
    act(&mut game, attack(right, second));
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, attack(left, first));
    finish_combat_choice(&mut game);
    let defenders: Vec<_> = game.state.attackers.iter().map(|a| a.defender).collect();
    assert_eq!(
        defenders,
        vec![
            Some(CombatDefender::Player(owner)),
            Some(CombatDefender::Planeswalker(second)),
            Some(CombatDefender::Planeswalker(first)),
        ]
    );
}

#[test]
fn exact_walker_requirements_reassign_tied_attackers_on_a_large_defender_board() {
    const LOYALTY_TWICE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AllowControlledPlaneswalkerLoyaltyTwiceThisTurn],
        ),
        ..CardRules::EMPTY
    };
    const WALKERS: [&str; 9] = [
        "Liliana, Dreadhorde General",
        "Elspeth, Storm Slayer",
        "Chandra, Awakened Inferno",
        "Ajani, Strength of the Pride",
        "Gideon Blackblade",
        "Narset, Parter of Veils",
        "Sorin, Vengeful Bloodlord",
        "Teferi, Time Raveler",
        "Nissa, Who Shakes the World",
    ];
    let mut rules = WALKERS.map(|name| (card(name), &EXACT_DEFENDER)).to_vec();
    rules.push((card("Opt"), &LOYALTY_TWICE));
    let _rules = fixture_rules::activate(&rules);
    let owner = Player::P0;
    let opponent = owner.other();
    for all_relevant in [false, true] {
        let mut game = scenario(owner);
        let watchers = WALKERS.map(|name| {
            let id = put(&mut game, owner, name, Zone::Battlefield);
            game.add_counter(id, CounterKind::Loyalty, 5);
            game.object_ref(id)
        });
        put(&mut game, owner, "Tomik, Orzhov Lawmage", Zone::Battlefield);
        let left = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let right = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let twice = put(&mut game, owner, "Opt", Zone::Hand);
        cast(&mut game, twice, None);
        settle(&mut game);
        let first = watchers[0];
        let second = watchers[1];
        require_exact_defender(&mut game, first, Some(left));
        require_exact_defender(&mut game, first, Some(right));
        require_exact_defender(&mut game, second, Some(left));
        if all_relevant {
            for &extra in &watchers[2..] {
                require_exact_defender(&mut game, extra, Some(left));
            }
        }
        advance_to_attackers_for(&mut game, opponent);
        let attack = |card, defender| Action::AttackPlaneswalker { card, defender };
        reject(&mut game, attack(left, first));
        act(&mut game, attack(left, second));
        reject(&mut game, Action::FinishAttackers);
        act(&mut game, attack(right, first));
        finish_combat_choice(&mut game);
    }
}

const COMPANY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantAttackAlone],
    }],
    ..CardRules::EMPTY
};

#[test]
fn exact_walker_completion_scores_a_raw_attacker_beyond_the_bounded_inventory() {
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Elspeth, Storm Slayer"), &EXACT_DEFENDER),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let first = walker(&mut game, owner);
    let second = put(&mut game, owner, "Elspeth, Storm Slayer", Zone::Battlefield);
    game.add_counter(second, CounterKind::Loyalty, 5);
    let second = game.object_ref(second);
    let early = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    for _ in 0..64 {
        put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    }
    let late = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    require_exact_defender(&mut game, first, Some(early));
    require_exact_defender(&mut game, second, Some(late));
    advance_to_attackers_for(&mut game, attacker);

    // The late attacker is a valid raw choice even though the menu omits
    // it, and the other independently required attack remains mandatory.
    reject(&mut game, Action::FinishAttackers);
    let action = Action::AttackPlaneswalker {
        card: late,
        defender: second,
    };
    let menu = game.legal_action_space();
    assert!(menu.manual_actions);
    assert!(!game.legal_actions().contains(&action));
    act(&mut game, action);
    reject(&mut game, Action::FinishAttackers);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: early,
            defender: first,
        },
    );
    finish_combat_choice(&mut game);
    assert_eq!(game.state.attackers.len(), 2);
    assert_eq!(
        game.state.attackers[0].defender,
        Some(CombatDefender::Planeswalker(second))
    );
}

#[test]
fn selected_attackers_do_not_hide_a_remaining_exact_walker_requirement() {
    let _rules = fixture_rules::activate(&[(card("Liliana, Dreadhorde General"), &EXACT_DEFENDER)]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let defender = walker(&mut game, owner);
    let candidates = (0..65)
        .map(|_| put(&mut game, attacker, "Bear Cub", Zone::Battlefield))
        .collect::<Vec<_>>();
    require_exact_defender(&mut game, defender, Some(candidates[0]));
    advance_to_attackers_for(&mut game, attacker);
    let first = game
        .state
        .combat_rules
        .as_ref()
        .unwrap()
        .planeswalker_attack_requirements[0];
    let more = candidates[1..]
        .iter()
        .map(|&card| PlaneswalkerAttackRequirementView {
            attacker: game.object_ref(card),
            ..first
        })
        .collect::<Vec<_>>();
    game.state
        .combat_rules
        .as_mut()
        .unwrap()
        .planeswalker_attack_requirements
        .extend(more);

    for &card in &candidates[..64] {
        act(&mut game, Action::AttackPlaneswalker { card, defender });
    }
    reject(&mut game, Action::FinishAttackers);
    let mut misassigned = game.clone();
    act(
        &mut misassigned,
        Action::Attack {
            card: candidates[64],
        },
    );
    reject(&mut misassigned, Action::FinishAttackers);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: candidates[64],
            defender,
        },
    );
    finish_combat_choice(&mut game);
    assert_eq!(game.state.attackers.len(), 65);
}

#[test]
fn a_controller_goad_ties_an_exact_walker_requirement_on_an_oversized_board() {
    const GOAD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::GoadTargets],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Opt"), &GOAD),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let defender = walker(&mut game, owner);
    let required = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    for _ in 0..64 {
        put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    }
    let island = put(&mut game, attacker, "Island", Zone::Battlefield);
    let goad = put(&mut game, attacker, "Opt", Zone::Hand);
    require_exact_defender(&mut game, defender, Some(required));
    for _ in 0..32 {
        if game.state.active == attacker && game.state.step == Step::Main1 {
            break;
        }
        let action = match game.state.pending {
            Pending::Priority => Action::Pass,
            Pending::Attackers => Action::FinishAttackers,
            Pending::Blockers => Action::FinishBlockers,
            ref pending => panic!("unexpected decision before the goad: {pending:?}"),
        };
        act(&mut game, action);
    }
    assert_eq!(
        (game.state.active, game.state.step),
        (attacker, Step::Main1)
    );
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, goad, Some(Target::Card(required)));
    settle(&mut game);
    advance_to_attackers_for(&mut game, attacker);

    // Goad requires any attack and prefers the opposing player. Each route
    // fulfills that first requirement and exactly one destination requirement.
    reject(&mut game, Action::FinishAttackers);
    let mut by_walker = game.clone();
    act(
        &mut by_walker,
        Action::AttackPlaneswalker {
            card: required,
            defender,
        },
    );
    finish_combat_choice(&mut by_walker);
    act(&mut game, Action::Attack { card: required });
    finish_combat_choice(&mut game);
    assert_eq!(
        game.state.attackers[0].defender,
        Some(CombatDefender::Player(owner))
    );
}

#[test]
fn partial_taxed_attack_requires_company_when_the_extended_attack_can_be_funded() {
    const MANA_COMPANY: CardRules = CardRules {
        activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
            ManaProduction::colored(ChoiceColor::Green, 2),
        )])],
        ..COMPANY
    };
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Hill Giant"), &MANA_COMPANY),
        (card("Swiftfoot Boots"), &ATTACK_TAX),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    for (restricted, use_lands) in [(false, false), (true, false), (false, true)] {
        let mut game = scenario(owner);
        let defender = walker(&mut game, owner);
        put(&mut game, owner, "Tomik, Orzhov Lawmage", Zone::Battlefield);
        put(&mut game, owner, "Swiftfoot Boots", Zone::Battlefield);
        let company = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        let volunteer = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
        let lands = use_lands.then(|| {
            [
                put(&mut game, attacker, "Plains", Zone::Battlefield),
                put(&mut game, attacker, "Plains", Zone::Battlefield),
            ]
        });
        for _ in 0..64 {
            put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
        }
        require_exact_defender(&mut game, defender, Some(company));
        advance_to_attackers_for(&mut game, attacker);
        let mana = if use_lands {
            [0; 6]
        } else {
            [0, 0, 0, 0, 2, 0]
        };
        game.state.players[attacker.index()].mana = mana;
        if restricted {
            game.add_produced_mana_lot(
                attacker,
                mana,
                mana_lots::Quality {
                    restriction: ManaRestrictionView::CreatureSpells,
                    ..mana_lots::Quality::ORDINARY
                },
            );
        }

        act(&mut game, Action::Attack { card: volunteer });
        if !restricted {
            let company_attack = Action::AttackPlaneswalker {
                card: company,
                defender,
            };
            let mut extended = game.clone();
            assert_eq!(
                extended.apply(attacker, company_attack),
                Ok(()),
                "required company should be payable with lands={use_lands}"
            );
            reject(&mut game, Action::FinishAttackers);
            game = extended;
        }
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 2);
        if restricted {
            assert!(!game.object_view(company).tapped);
            choose(
                &mut game,
                |action| matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == company),
            );
        }
        if let Some(lands) = lands {
            for card in lands {
                act(&mut game, Action::TapMana { card });
            }
        }
        choose(&mut game, |action| {
            matches!(action, Action::PayAttackCost { .. })
        });
        assert_eq!(game.state.attackers.len(), if restricted { 1 } else { 2 });
    }
}

#[test]
fn a_taxable_lone_attacker_can_use_the_required_walker_attacker_as_its_companion() {
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Hill Giant"), &COMPANY),
        (card("Swiftfoot Boots"), &ATTACK_TAX),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let source = walker(&mut game, owner);
    put(&mut game, owner, "Tomik, Orzhov Lawmage", Zone::Battlefield);
    put(&mut game, owner, "Swiftfoot Boots", Zone::Battlefield);
    // This earlier optional creature can occupy the limited walker, but doing
    // so is not a useful completion for the chosen attack.
    put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let required = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let company = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, attacker, "Plains", Zone::Battlefield);
    }
    require_exact_defender(&mut game, source, Some(required));
    advance_to_attackers_for(&mut game, attacker);
    act(&mut game, Action::Attack { card: company });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: required,
            defender: source,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert_eq!(
        game.state.pending,
        Pending::AttackPayment { player: attacker }
    );
    assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 2);
}

#[test]
fn a_required_walker_companion_cannot_also_pay_the_lone_attackers_tax() {
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Hill Giant"), &COMPANY),
        (card("Swiftfoot Boots"), &ATTACK_TAX),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    for lands in [1, 2] {
        let mut game = scenario(owner);
        let source = walker(&mut game, owner);
        put(&mut game, owner, "Tomik, Orzhov Lawmage", Zone::Battlefield);
        put(&mut game, owner, "Swiftfoot Boots", Zone::Battlefield);
        let elf = put(&mut game, attacker, "Llanowar Elves", Zone::Battlefield);
        let giant = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        for _ in 0..lands {
            put(&mut game, attacker, "Plains", Zone::Battlefield);
        }
        require_exact_defender(&mut game, source, Some(elf));
        advance_to_attackers_for(&mut game, attacker);
        game.state.players[attacker.index()].mana = [0; 6];
        let paid_attack = Action::Attack { card: giant };
        let free_attack = Action::AttackPlaneswalker {
            card: elf,
            defender: source,
        };
        if lands == 1 {
            assert!(!game.legal_actions().contains(&paid_attack));
            reject(&mut game, paid_attack.clone());
            act(&mut game, free_attack);
            reject(&mut game, paid_attack);
            finish_combat_choice(&mut game);
            assert_eq!(game.state.attackers.len(), 1);
            assert_eq!(game.state.attackers[0].card, elf);
        } else {
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == paid_attack)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(attacker, game.revision(), index)
                .unwrap();
            act(&mut game, paid_attack);
            assert_eq!(game.snapshot(), indexed.snapshot());
            act(&mut game, free_attack);
            act(&mut game, Action::FinishAttackers);
            assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 2);
            assert!(game.object_view(elf).tapped);
        }
    }
}

#[test]
fn an_optional_paid_companion_can_leave_the_required_mana_creature_untapped() {
    let _rules = fixture_rules::activate(&[
        (card("Liliana, Dreadhorde General"), &EXACT_DEFENDER),
        (card("Hill Giant"), &COMPANY),
    ]);
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let source = walker(&mut game, owner);
    put(
        &mut game,
        owner,
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );
    let elf = put(&mut game, attacker, "Llanowar Elves", Zone::Battlefield);
    let bears = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    let plains = put(&mut game, attacker, "Plains", Zone::Battlefield);
    require_exact_defender(&mut game, source, Some(elf));
    advance_to_attackers_for(&mut game, attacker);
    game.state.players[attacker.index()].mana = [0; 6];
    act(&mut game, Action::Attack { card: giant });
    reject(&mut game, Action::Attack { card: elf });
    act(&mut game, Action::Attack { card: bears });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 2);
    assert!(!game.object_view(elf).tapped);
    act(&mut game, Action::TapMana { card: plains });
    choose(
        &mut game,
        |action| matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elf),
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayAttackCost { .. })
    });
    assert!(game.object_view(elf).tapped);
    assert_eq!(game.state.pending, Pending::Priority);
}
