//! Separate declaration chooser, blocking controller and optional payer.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let ix = g
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| {
            panic!(
                "missing {action:?} in {:?} pending {:?}",
                g.legal_actions(),
                g.state.pending
            )
        });
    let mut other = scenario(Q);
    other.restore(&before).unwrap();
    other
        .apply_index(other.actor().unwrap(), other.revision(), ix)
        .unwrap();
    assert_eq!(before, g.snapshot());
    act(g, action);
    assert_eq!(other.snapshot(), g.snapshot());
}

const CHOOSE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RequireAndChooseOpposingBlocksThisTurn],
    ),
    ..CardRules::EMPTY
};
const TAXED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceCombatDeclarationTax(1)],
    }],
    ..CardRules::EMPTY
};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentCreatureBlocksSmall,
        &[Instruction::damage_players(
            PlayerSet::EventObjectController,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
fn force(g: &mut Game, caster: Player) {
    let spell = spawn(g, caster, Card::Shock, Zone::Hand);
    cast(g, spell, None);
    settle(g);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn declare(g: &mut Game, attackers: &[CardId]) {
    attack(g, attackers);
    passes(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}
fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}
#[test]
fn mandatory_blocks_include_late_entrants_without_revealing_partial_declarations() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE), (Card::GrizzlyBears, &WATCH)]);
    for attacking in [P, Q] {
        let defending = attacking.other();
        let mut g = scenario(attacking);
        let attacker = spawn(&mut g, attacking, Card::GrizzlyBears, Zone::Battlefield);
        let first = put(&mut g, defending, "Bear Cub", Zone::Battlefield);
        let tapped = put(&mut g, defending, "Bear Cub", Zone::Battlefield);
        let private = put(&mut g, defending, "Island", Zone::Hand);
        g.state.objects[tapped as usize].tapped = true;
        force(&mut g, attacking);
        force(&mut g, attacking);
        let late = put(&mut g, defending, "Llanowar Elves", Zone::Battlefield);
        declare(&mut g, &[attacker]);
        assert_eq!(g.actor(), Some(attacking));
        assert_eq!(
            g.observe(defending).opposing_block_choices.unwrap()[defending.index()],
            2
        );
        assert_eq!(g.maximum_weighted_block_requirements(&[]), Some(4));
        assert!(g.observe(attacking).objects.iter().all(|o| o.id != private));
        let before = g.snapshot();
        assert_eq!(
            g.apply(defending, block(first, attacker)),
            Err(Error::WrongActor)
        );
        assert_eq!(before, g.snapshot());
        reject(&mut g, block(tapped, attacker));
        reject(&mut g, Action::FinishBlockers);
        branch(&mut g, block(first, attacker));
        assert_eq!(g.observe(attacking).blocks, [(first, attacker)]);
        assert!(g.observe(defending).blocks.is_empty());
        reject(&mut g, Action::FinishBlockers);
        branch(&mut g, block(late, attacker));
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(
            g.observe(defending).blocks,
            [(first, attacker), (late, attacker)]
        );
        assert_eq!(g.object_view(late).controller, defending);
        settle(&mut g);
        assert_eq!(g.state.players[defending.index()].life, 19);
        assert_eq!(g.state.players[attacking.index()].life, 20);
    }
}
#[test]
fn payment_uses_defenders_resources_and_refusal_restarts_the_whole_proposal() {
    let taxed = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE), (taxed, &TAXED)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let free = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let payer = spawn(&mut g, Q, taxed, Zone::Battlefield);
    force(&mut g, P);
    declare(&mut g, &[attacker]);
    g.state.players[Q.index()].mana = [0; 6];
    g.state.players[P.index()].mana = [0; 6];
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let start = g.snapshot();
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block(free, attacker));
    let mut just_free = g.clone();
    act(&mut just_free, Action::FinishBlockers);
    assert_eq!(just_free.state.blocks.as_slice(), &[(free, attacker)]);
    branch(&mut g, block(payer, attacker));
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(P).block_payment.unwrap().player, Q);
    assert_eq!(g.observe(Q).blocks, [(free, attacker), (payer, attacker)]);
    assert!(g.state.blocks.is_empty());
    let mut declined = g.clone();
    branch(&mut declined, Action::AbortBlockPayment);
    assert_eq!(declined.actor(), Some(P));
    assert_eq!(declined.snapshot(), start);
    let before = g.snapshot();
    assert_eq!(
        g.apply(P, Action::TapMana { card: land }),
        Err(Error::WrongActor)
    );
    assert_eq!(g.snapshot(), before);
    branch(&mut g, Action::TapMana { card: land });
    let mut rollback = g.clone();
    act(&mut rollback, Action::AbortBlockPayment);
    while matches!(rollback.state.pending, Pending::ManaRollback { .. }) {
        assert_eq!(rollback.actor(), Some(Q));
        branch(&mut rollback, Action::ChooseManaRollback { keep: false });
    }
    assert_eq!(rollback.snapshot(), start);
    branch(
        &mut g,
        Action::PayBlockCost {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    assert_eq!(
        g.state.blocks.as_slice(),
        &[(free, attacker), (payer, attacker)]
    );
    assert!(g.object_view(land).tapped);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn proposing_a_taxed_block_cannot_probe_private_mana_sources() {
    const GREEN: Mana = [0, 0, 0, 0, 1, 0];
    const FUEL: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::ZERO
                },
                &[Instruction::AddMana(ManaProduction::Tagged {
                    production: &ManaProduction::Fixed(GREEN),
                    quality: &ManaQuality::THROUGH_TURN,
                })],
            )
        }],
        ..CardRules::EMPTY
    };
    let taxed = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &CHOOSE),
        (taxed, &TAXED),
        (Card::GrizzlyBears, &FUEL),
    ]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let payer = spawn(&mut g, Q, taxed, Zone::Battlefield);
    force(&mut g, P);
    attack(&mut g, &[attacker]);
    g.state.players[Q.index()].mana = [0; 6];
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(Q));
    let mut private = g.clone();
    let fuel = spawn(&mut private, Q, Card::GrizzlyBears, Zone::Hand);
    put(&mut g, Q, "Island", Zone::Hand);
    let activate = Action::ActivateMana {
        card: fuel,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: GREEN,
    };
    reject(&mut g, activate.clone());
    // Exiling a hand card is a manual mana ability. Generate the mana at
    // priority and retain it across the step boundary on the paid branch.
    let mut funded = private.clone();
    branch(&mut funded, activate);
    passes(&mut funded);
    assert_eq!(funded.state.pending, Pending::Blockers);
    assert_eq!(funded.state.players[Q.index()].mana, GREEN);
    branch(&mut funded, block(payer, attacker));
    branch(&mut funded, Action::FinishBlockers);
    branch(&mut funded, Action::PayBlockCost { payment: GREEN });
    assert_eq!(funded.state.blocks.as_slice(), &[(payer, attacker)]);
    assert_eq!(funded.object_view(fuel).zone, Zone::Exile);

    // With no activation, neither private hand can change the proposer's
    // information or skip the defender's payment decision.
    act(&mut g, Action::Pass);
    act(&mut private, Action::Pass);
    let view = |game: &Game| serde_json::to_value(game.observe(P)).unwrap();
    let before = g.snapshot();
    let private_before = private.snapshot();
    for action in [block(payer, attacker), Action::FinishBlockers] {
        assert_eq!(view(&g), view(&private));
        assert_eq!(g.legal_actions(), private.legal_actions());
        branch(&mut g, action.clone());
        branch(&mut private, action);
    }
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(private.actor(), Some(Q));
    assert_eq!(view(&g), view(&private));
    for game in [&mut g, &mut private] {
        reject(game, Action::PayBlockCost { payment: GREEN });
        branch(game, Action::AbortBlockPayment);
    }
    assert_eq!(g.snapshot(), before);
    assert_eq!(private.snapshot(), private_before);
}

#[test]
fn evasion_and_menace_restrict_the_chooser_and_an_unrelated_activation_does_not_take_over() {
    const MENACE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        keywords: Keywords::MENACE,
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE), (Card::HillGiant, &MENACE)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    force(&mut g, Q);
    let mut ordinary = g.clone();
    declare(&mut ordinary, &[attacker, flyer]);
    assert_eq!(ordinary.actor(), Some(Q));
    force(&mut g, P);
    let mut lone = g.clone();
    declare(&mut lone, &[attacker, flyer]);
    reject(&mut lone, block(bear, flyer));
    reject(&mut lone, block(bear, attacker));
    act(&mut lone, Action::FinishBlockers);
    let second = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    declare(&mut g, &[attacker, flyer]);
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block(bear, attacker));
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block(second, attacker));
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), 2);
}
#[test]
fn global_block_choice_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE)]);
    let mut g = scenario(P);
    force(&mut g, P);
    let turn = g.state.turn;
    for _ in 0..40 {
        if g.state.turn != turn {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(turn, g.state.turn);
    assert!(g.observe(P).opposing_block_choices.is_none());
}

#[test]
fn mandatory_free_blocks_past_the_optimizer_prefix_are_checked_with_bounded_work() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE)]);
    for count in [65usize, 129] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        force(&mut g, P);
        for _ in 0..64 {
            put(&mut g, Q, "Forest", Zone::Battlefield);
        }
        let blockers: Vec<_> = (0..count)
            .map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        declare(&mut g, &[attacker]);
        for &blocker in &blockers[..count - 1] {
            g.record_block(blocker, attacker);
        }
        Game::take_block_pair_checks();
        reject(&mut g, Action::FinishBlockers);
        assert!(Game::take_block_pair_checks() <= 4 * 192);
        act(&mut g, block(blockers[count - 1], attacker));
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.len(), count);
    }
}

#[test]
fn a_late_flying_or_reach_blocker_is_still_required_after_many_ground_creatures() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE)]);
    for (name, menace) in [
        ("Serra Angel", false),
        ("Giant Spider", false),
        ("Giant Spider", true),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        if menace {
            g.state.objects[attacker as usize].gained_keywords = Keywords::MENACE;
        }
        force(&mut g, P);
        for _ in 0..64 {
            put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        }
        let first = put(&mut g, Q, name, Zone::Battlefield);
        let needed = if menace {
            let mut unable = g.clone();
            declare(&mut unable, &[attacker]);
            act(&mut unable, Action::FinishBlockers);
            vec![first, put(&mut g, Q, name, Zone::Battlefield)]
        } else {
            vec![first]
        };
        declare(&mut g, &[attacker]);
        Game::take_block_pair_checks();
        reject(&mut g, Action::FinishBlockers);
        assert!(Game::take_block_pair_checks() <= 4 * 192);
        for &blocker in &needed {
            branch(&mut g, block(blocker, attacker));
        }
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.len(), needed.len());
    }
}

#[test]
fn a_late_ground_attacker_still_needs_every_free_blocker_after_many_fliers() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE)]);
    let mut g = scenario(P);
    let mut attackers = [(); 3]
        .map(|_| put(&mut g, P, "Serra Angel", Zone::Battlefield))
        .to_vec();
    let ground = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    attackers.push(ground);
    force(&mut g, P);
    let blockers = [(); 64].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
    declare(&mut g, &attackers);
    Game::take_block_pair_checks();
    reject(&mut g, Action::FinishBlockers);
    assert!(Game::take_block_pair_checks() <= 4 * 192);
    branch(&mut g, block(blockers[0], ground));
    for &blocker in &blockers[1..63] {
        g.record_block(blocker, ground);
    }
    reject(&mut g, Action::FinishBlockers);
    branch(&mut g, block(blockers[63], ground));
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), blockers.len());
}

#[test]
fn occupied_single_block_slots_do_not_hide_the_last_open_attacker() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE)]);
    for count in [65, 129] {
        let mut g = scenario(P);
        let attackers: Vec<_> = (0..count)
            .map(|_| {
                let id = put(&mut g, P, "Hill Giant", Zone::Battlefield);
                g.state.objects[id as usize].gained_keywords = Keywords::MAX_ONE_BLOCKER;
                id
            })
            .collect();
        let blockers: Vec<_> = (0..count)
            .map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        force(&mut g, P);
        declare(&mut g, &attackers);
        let last = count - 1;
        for i in 0..last {
            g.record_block(blockers[i], attackers[i]);
        }
        Game::take_block_pair_checks();
        reject(&mut g, Action::FinishBlockers);
        assert!(Game::take_block_pair_checks() <= 4 * 192);
        reject(&mut g, block(blockers[last], attackers[0]));
        branch(&mut g, block(blockers[last], attackers[last]));
        // All slots are now occupied. An extra free blocker is unable to block.
        let mut full = g.clone();
        let extra = put(&mut full, Q, "Bear Cub", Zone::Battlefield);
        reject(&mut full, block(extra, attackers[last]));
        branch(&mut full, Action::FinishBlockers);
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.len(), count);
        assert_eq!(full.state.blocks, g.state.blocks);
    }
}

#[test]
fn indexed_blocks_reserve_the_late_reach_witness_with_unrelated_static_rules() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOOSE), (Card::GrizzlyBears, &TAXED)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    spawn(&mut g, P, Card::GrizzlyBears, Zone::Battlefield);
    force(&mut g, P);
    for _ in 0..64 {
        put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    }
    let spider = put(&mut g, Q, "Giant Spider", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    reject(&mut g, Action::FinishBlockers);
    branch(&mut g, block(spider, attacker));
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.as_slice(), &[(spider, attacker)]);
}

#[test]
fn distinct_keyword_sources_on_an_otherwise_identical_late_blocker_are_respected() {
    const DELVED: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::DelvedCreatureKeywords(
                Keywords::FLYING,
            )],
        }],
        ..CardRules::EMPTY
    };
    let bear = Card::from_name("Bear Cub").unwrap();
    for kind in ["equipment", "delve", "counter"] {
        let mut rules = vec![(Card::Shock, &CHOOSE)];
        if kind == "delve" {
            rules.push((bear, &DELVED));
        }
        let _rules = fixture_rules::activate(&rules);
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        let bears = [(); 65].map(|_| spawn(&mut g, Q, bear, Zone::Battlefield));
        let last = bears[64];
        let recipient = g.object_ref(last);
        match kind {
            "equipment" => {
                // Both attachment and bearer predate the current turn.
                let equipment = put(&mut g, Q, "Kitesail", Zone::Battlefield);
                assert!(g.attach_equipment(g.object_ref(equipment), recipient));
                g.state.entered_this_turn = None;
            }
            "delve" => g
                .state
                .roles
                .get_or_insert_default()
                .record_delved_keywords(recipient, Keywords::FLYING),
            _ => g.add_counter(last, CounterKind::Flying, 1),
        }
        assert!(g.keywords(last).contains(Keywords::FLYING), "{kind}");
        assert!(!g.keywords(bears[0]).contains(Keywords::FLYING));
        force(&mut g, P);
        declare(&mut g, &[attacker]);
        Game::take_block_pair_checks();
        reject(&mut g, Action::FinishBlockers);
        assert!(Game::take_block_pair_checks() <= 4 * 192);
        reject(&mut g, block(bears[0], attacker));
        branch(&mut g, block(last, attacker));
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.as_slice(), &[(last, attacker)]);
    }
}
