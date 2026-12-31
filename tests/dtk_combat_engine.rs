//! Live declaration restrictions and costs used by Dragons of Tarkir.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const ASSASSIN: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::NO_GREATER_POWER_BLOCKERS,
    ..CardRules::EMPTY
};

const ZURGO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBlockAttackersWithPowerAtLeast(
            2,
        )],
    }],
    ..CardRules::EMPTY
};

fn declare_attackers(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn attacker_and_blocker_power_restrictions_use_live_power_on_the_correct_side() {
    let zurgo = Card::from_name("Bear Cub").unwrap();
    let assassin = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(zurgo, &ZURGO), (assassin, &ASSASSIN)]);
    let mut game = scenario(P);
    let assassin = spawn(&mut game, P, assassin, Zone::Battlefield);
    let attacker_zurgo = spawn(&mut game, P, zurgo, Zone::Battlefield);
    let weaker = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let equal = put(&mut game, Q, "Silvercoat Lion", Zone::Battlefield);
    let blocker_zurgo = spawn(&mut game, Q, zurgo, Zone::Battlefield);
    declare_attackers(&mut game, &[assassin, attacker_zurgo, weaker]);

    let block = |blocker, attacker| Action::Block { blocker, attacker };
    reject(&mut game, block(ordinary, assassin));
    assert!(game.legal_actions().contains(&block(equal, assassin)));
    assert!(
        game.legal_actions()
            .contains(&block(ordinary, attacker_zurgo))
    );
    reject(&mut game, block(blocker_zurgo, assassin));
    reject(&mut game, block(blocker_zurgo, attacker_zurgo));
    assert!(game.legal_actions().contains(&block(blocker_zurgo, weaker)));

    let mut buffed = game.clone();
    buffed.add_counter(assassin, CounterKind::PlusOne, 1);
    assert!(buffed.legal_actions().contains(&block(ordinary, assassin)));
    buffed.add_counter(weaker, CounterKind::PlusOne, 1);
    reject(&mut buffed, block(blocker_zurgo, weaker));

    let exact = game.object_ref(blocker_zurgo);
    game.remove_abilities_exact(&[exact], exact, Q, AnimationDuration::Permanent);
    let choice = block(blocker_zurgo, attacker_zurgo);
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    let mut fork = scenario(P);
    fork.restore(&before).unwrap();
    fork.apply_index(Q, fork.revision(), index).unwrap();
    assert_eq!(game.snapshot(), before);
    act(&mut game, choice);
    assert_eq!(game.snapshot(), fork.snapshot());
}

const BEHEMOTH: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::SourceCombatDeclarationTax(2),
            StaticAbilityFragment::AttacksEachCombat,
            StaticAbilityFragment::BlocksEachCombat,
            StaticAbilityFragment::BlockAdditionalAttackers(Some(1)),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_tapped_attacker_and_restricted_mana_do_not_fund_its_own_attack_cost() {
    let card = Card::from_name("Llanowar Elves").unwrap();
    let _rules = fixture_rules::activate(&[(card, &BEHEMOTH)]);
    let mut game = scenario(P);
    let behemoth = spawn(&mut game, P, card, Zone::Battlefield);
    let camp = put(&mut game, P, "Base Camp", Zone::Battlefield);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    let green = [0, 0, 0, 0, 1, 0];
    act(
        &mut game,
        Action::ActivateMana {
            card: camp,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: green,
        },
    );

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    let attack = Action::Attack { card: behemoth };
    reject(&mut game, attack.clone());
    assert!(game.legal_actions().contains(&Action::FinishAttackers));

    let second = put(&mut game, P, "Forest", Zone::Battlefield);
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(P).attack_payment.unwrap().generic, 2);
    assert!(game.object_view(behemoth).tapped);
    reject(&mut game, Action::TapMana { card: behemoth });
    for card in [forest, second] {
        act(&mut game, Action::TapMana { card });
    }
    act(
        &mut game,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 2, 0],
        },
    );
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.attackers[0].card, behemoth);
    assert_eq!(game.state.players[P.index()].mana, green);
}

#[test]
fn a_paid_behemoth_blocks_twice_without_a_second_tax_and_combines_with_each_blocker_tax() {
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &BEHEMOTH)]);
    let mut game = scenario(P);
    let behemoth = spawn(&mut game, Q, card, Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let angel = put(&mut game, P, "Archangel of Tithes", Zone::Battlefield);
    declare_attackers(&mut game, &[first, second, angel]);
    game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 3];
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
    for attacker in [first, second] {
        act(
            &mut game,
            Action::Block {
                blocker: behemoth,
                attacker,
            },
        );
    }
    reject(
        &mut game,
        Action::Block {
            blocker: ordinary,
            attacker: first,
        },
    );

    let declaration = game.snapshot();
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 3);
    let mut cancelled = game.clone();
    act(&mut cancelled, Action::AbortBlockPayment);
    assert_eq!(cancelled.snapshot(), declaration);

    let payment = Action::PayBlockCost {
        payment: [0, 0, 0, 0, 0, 3],
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &payment)
        .unwrap();
    let mut fork = scenario(P);
    fork.restore(&saved).unwrap();
    fork.apply_index(Q, fork.revision(), index).unwrap();
    act(&mut game, payment);
    assert_eq!(game.snapshot(), fork.snapshot());
    assert_eq!(
        game.state.blocks.as_slice(),
        &[(behemoth, first), (behemoth, second)]
    );
}

#[test]
fn a_menace_bundle_needs_the_price_of_the_cheapest_eligible_distinct_blocker() {
    const MENACE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        keywords: Keywords::MENACE,
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &BEHEMOTH), (Card::HillGiant, &MENACE)]);
    let mut game = scenario(P);
    let attacker = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let behemoth = spawn(&mut game, Q, card, Zone::Battlefield);
    let second = spawn(&mut game, Q, card, Zone::Battlefield);
    declare_attackers(&mut game, &[attacker]);
    game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 2];
    let paid_block = Action::Block {
        blocker: behemoth,
        attacker,
    };
    reject(&mut game, paid_block.clone());
    assert!(game.legal_actions().contains(&Action::FinishBlockers));

    let free = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, paid_block);
    reject(
        &mut game,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: free,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 2);
    act(
        &mut game,
        Action::PayBlockCost {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(
        game.state.blocks.as_slice(),
        &[(behemoth, attacker), (free, attacker)]
    );
}

#[test]
fn each_attacking_behemoth_stacks_its_own_tax_with_the_chosen_defender_tax() {
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &BEHEMOTH)]);
    let mut game = scenario(P);
    let first = spawn(&mut game, P, card, Zone::Battlefield);
    let second = spawn(&mut game, P, card, Zone::Battlefield);
    put(&mut game, Q, "Archangel of Tithes", Zone::Battlefield);
    let walker = put(&mut game, Q, "Oko, the Ringleader", Zone::Battlefield);
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    let defender = game.object_ref(walker);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 5];
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: first,
            defender,
        },
    );
    let attack_player = Action::Attack { card: second };
    reject(&mut game, attack_player.clone());
    game.state.players[P.index()].mana[5] = 6;
    act(&mut game, attack_player);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(P).attack_payment.unwrap().generic, 6);
    act(
        &mut game,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, 6],
        },
    );
    assert_eq!(
        game.state.attackers[0].defender,
        Some(CombatDefender::Planeswalker(defender))
    );
    assert_eq!(
        game.state.attackers[1].defender,
        Some(CombatDefender::Player(Q))
    );
}

#[test]
fn a_source_tax_does_not_hide_a_free_blockers_lure_requirement() {
    const LURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
        }],
        ..CardRules::EMPTY
    };
    let behemoth_card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(behemoth_card, &BEHEMOTH), (Card::GoblinPiker, &LURE)]);
    for (tapped, available) in [(false, 0), (false, 2), (true, 2)] {
        let mut game = scenario(P);
        let lure = spawn(&mut game, P, Card::GoblinPiker, Zone::Battlefield);
        let ordinary = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let required = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let irrelevant = spawn(&mut game, Q, behemoth_card, Zone::Battlefield);
        game.state.objects[irrelevant as usize].tapped = tapped;
        declare_attackers(&mut game, &[lure, ordinary]);
        game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, available];

        reject(
            &mut game,
            Action::Block {
                blocker: required,
                attacker: ordinary,
            },
        );
        act(
            &mut game,
            Action::Block {
                blocker: required,
                attacker: lure,
            },
        );
        act(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.as_slice(), &[(required, lure)]);
        assert!(game.observe(Q).block_payment.is_none());
    }
}

const MUST_ATTACK: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_paid_declaration_need_not_add_an_attacker_that_consumes_its_funding() {
    let behemoth_def = Card::from_name("Bear Cub").unwrap();
    let elves_def = Card::from_name("Llanowar Elves").unwrap();
    let _rules = fixture_rules::activate(&[(behemoth_def, &BEHEMOTH), (elves_def, &MUST_ATTACK)]);
    for global in [false, true] {
        let mut game = scenario(P);
        let behemoth = spawn(&mut game, P, behemoth_def, Zone::Battlefield);
        let elves = spawn(&mut game, P, elves_def, Zone::Battlefield);
        let forest = put(&mut game, P, "Forest", Zone::Battlefield);
        game.state.players[P.index()].mana = [0; 6];
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        if global {
            game.state
                .combat_rules
                .get_or_insert_with(Default::default)
                .require_attack_until_cleanup[P.index()] = 1;
        }
        act(&mut game, Action::Attack { card: behemoth });
        reject(&mut game, Action::Attack { card: elves });

        let mut funded_addition = game.clone();
        put(&mut funded_addition, P, "Forest", Zone::Battlefield);
        reject(&mut funded_addition, Action::FinishAttackers);
        act(&mut funded_addition, Action::Attack { card: elves });
        act(&mut funded_addition, Action::FinishAttackers);

        let mut free_alternative = game.clone();
        free_alternative.move_object(forest, Zone::Exile);
        spawn(&mut free_alternative, P, elves_def, Zone::Battlefield);
        reject(&mut free_alternative, Action::FinishAttackers);

        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(P).attack_payment.unwrap().generic, 2);
        act(&mut game, Action::TapMana { card: forest });
        choose(
            &mut game,
            |action| matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elves),
        );
        act(
            &mut game,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 2, 0],
            },
        );
        assert_eq!(game.state.attackers.len(), 1);
        assert_eq!(game.state.attackers[0].card, behemoth);
    }
}

#[test]
fn a_free_attacker_needing_company_can_choose_the_fundable_taxed_companion() {
    const COMPANY: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CantAttackAlone],
        }],
        ..CardRules::EMPTY
    };
    let behemoth_def = Card::from_name("Bear Cub").unwrap();
    let elves_def = Card::from_name("Llanowar Elves").unwrap();
    let _rules = fixture_rules::activate(&[
        (behemoth_def, &BEHEMOTH),
        (elves_def, &BEHEMOTH),
        (Card::HillGiant, &COMPANY),
    ]);
    let mut game = scenario(P);
    let company = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let mana_behemoth = spawn(&mut game, P, elves_def, Zone::Battlefield);
    let plain_behemoth = spawn(&mut game, P, behemoth_def, Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;

    act(&mut game, Action::Attack { card: company });
    reject(
        &mut game,
        Action::Attack {
            card: mana_behemoth,
        },
    );
    act(
        &mut game,
        Action::Attack {
            card: plain_behemoth,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(P).attack_payment.unwrap().generic, 2);
}

#[test]
fn a_zero_price_declaration_without_chosen_combat_costs_builds_no_funding_arena() {
    let mut game = scenario(P);
    for _ in 0..128 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    Game::limit_next_legality_check(0);
    assert_eq!(
        game.check_work(|| game.combat_tax_fundable(P, 0)),
        Some(true)
    );
}

#[test]
fn paid_attackers_must_jointly_reassign_exact_walkers_at_the_same_total_price() {
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &BEHEMOTH)]);
    for defender_tax in [false, true] {
        let mut game = scenario(P);
        let left = spawn(&mut game, P, definition, Zone::Battlefield);
        let right = spawn(&mut game, P, definition, Zone::Battlefield);
        let walker = put(
            &mut game,
            Q,
            "Liliana, Dreadhorde General",
            Zone::Battlefield,
        );
        let other = put(&mut game, Q, "Elspeth, Storm Slayer", Zone::Battlefield);
        for id in [walker, other] {
            game.add_counter(id, CounterKind::Loyalty, 5);
        }
        put(&mut game, Q, "Tomik, Orzhov Lawmage", Zone::Battlefield);
        if defender_tax {
            put(&mut game, Q, "Archangel of Tithes", Zone::Battlefield);
        }
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        let total = if defender_tax { 6 } else { 4 };
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, total];
        let first = game.object_ref(walker);
        let second = game.object_ref(other);
        let switch_requirements = |branch: &mut Game| {
            for (card, defender) in [(left, first), (right, second)] {
                let attacker = branch.object_ref(card);
                let turn = branch.state.turn;
                branch
                    .state
                    .combat_rules
                    .get_or_insert_with(Default::default)
                    .planeswalker_attack_requirements
                    .push(PlaneswalkerAttackRequirementView {
                        attacker,
                        defender,
                        next_controller_turn: Some(turn),
                        first_declaration_reached: true,
                    });
            }
        };
        let attack = |card, defender| Action::AttackPlaneswalker { card, defender };

        // Build a crossed prefix separately so completion is checked even
        // when action generation already declines the first crossed pair.
        let mut crossed = game.clone();
        act(&mut crossed, attack(left, second));
        act(&mut crossed, attack(right, first));
        switch_requirements(&mut crossed);
        reject(&mut crossed, Action::FinishAttackers);

        switch_requirements(&mut game);
        act(&mut game, attack(left, first));
        act(&mut game, attack(right, second));
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(P).attack_payment.unwrap().generic, total);
        act(
            &mut game,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 0, total],
            },
        );
        assert_eq!(
            game.state.attackers[0].defender,
            Some(CombatDefender::Planeswalker(first))
        );
        assert_eq!(
            game.state.attackers[1].defender,
            Some(CombatDefender::Planeswalker(second))
        );
    }
}

#[test]
fn a_free_block_can_leave_an_independent_requirement_to_a_fundable_paid_blocker() {
    const MUST_BE_BLOCKED: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlocked],
        }],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &BEHEMOTH),
        (Card::GoblinPiker, &MUST_BE_BLOCKED),
    ]);
    let mut game = scenario(P);
    let required = spawn(&mut game, P, Card::GoblinPiker, Zone::Battlefield);
    let ordinary = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let free = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let paid = spawn(&mut game, Q, definition, Zone::Battlefield);
    declare_attackers(&mut game, &[required, ordinary]);

    let unrelated_block = Action::Block {
        blocker: free,
        attacker: ordinary,
    };
    game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, unrelated_block.clone());
    game.state.players[Q.index()].mana[5] = 2;
    let mut tapped = game.clone();
    tapped.state.objects[paid as usize].tapped = true;
    reject(&mut tapped, unrelated_block.clone());

    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &unrelated_block)
        .unwrap();
    let mut indexed = scenario(P);
    indexed.restore(&before).unwrap();
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    act(&mut game, unrelated_block);
    assert_eq!(game.snapshot(), indexed.snapshot());
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: paid,
            attacker: required,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 2);
    act(
        &mut game,
        Action::PayBlockCost {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(
        game.state.blocks.as_slice(),
        &[(free, ordinary), (paid, required)]
    );
}

#[test]
fn a_paid_declaration_can_drop_an_optional_tax_to_make_a_better_attack_payable() {
    const OPTIONAL: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SourceCombatDeclarationTax(2)],
        }],
        ..BEHEMOTH
    };
    let optional_def = Card::from_name("Bear Cub").unwrap();
    let elves_def = Card::from_name("Llanowar Elves").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BEHEMOTH),
        (optional_def, &OPTIONAL),
        (elves_def, &MUST_ATTACK),
    ]);
    for idle_attackers in [0, 5] {
        let mut game = scenario(P);
        let required = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        let optional = spawn(&mut game, P, optional_def, Zone::Battlefield);
        let elves = spawn(&mut game, P, elves_def, Zone::Battlefield);
        let forests = [
            put(&mut game, P, "Forest", Zone::Battlefield),
            put(&mut game, P, "Forest", Zone::Battlefield),
            put(&mut game, P, "Forest", Zone::Battlefield),
        ];
        // Optional creatures which cannot improve the score must not
        // crowd the paid/free substitution out of the funded search.
        for _ in 0..idle_attackers {
            put(&mut game, P, "Hill Giant", Zone::Battlefield);
        }
        game.state.players[P.index()].mana = [0; 6];
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;

        let mut all_free = game.clone();
        act(&mut all_free, Action::Attack { card: elves });
        act(&mut all_free, Action::FinishAttackers);
        assert!(all_free.observe(P).attack_payment.is_none());

        act(&mut game, Action::Attack { card: required });
        let mut overpaid = game.clone();
        act(&mut overpaid, Action::Attack { card: optional });
        reject(&mut overpaid, Action::FinishAttackers);

        act(&mut game, Action::Attack { card: elves });
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(P).attack_payment.unwrap().generic, 2);
        for card in forests[..2].iter().copied() {
            act(&mut game, Action::TapMana { card });
        }
        act(
            &mut game,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 2, 0],
            },
        );
        assert_eq!(game.state.attackers.len(), 2);
        assert_eq!(game.state.attackers[0].card, required);
        assert_eq!(game.state.attackers[1].card, elves);
    }
}

#[test]
fn paid_destination_swaps_still_search_when_all_omissions_exceed_the_bound() {
    let definition = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &BEHEMOTH)]);
    let mut game = scenario(P);
    let creatures = [(); 4].map(|()| spawn(&mut game, P, definition, Zone::Battlefield));
    let walker = put(
        &mut game,
        Q,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    put(&mut game, Q, "Tomik, Orzhov Lawmage", Zone::Battlefield);
    let defender = game.object_ref(walker);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 8];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;

    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: creatures[0],
            defender,
        },
    );
    for &card in &creatures[1..] {
        act(&mut game, Action::Attack { card });
    }
    // Four paid participants each have two routes. The sixteen fixed-member
    // assignments still fit even though adding omissions would yield 81.
    let attacker = game.object_ref(creatures[1]);
    let turn = game.state.turn;
    game.state
        .combat_rules
        .get_or_insert_with(Default::default)
        .planeswalker_attack_requirements
        .push(PlaneswalkerAttackRequirementView {
            attacker,
            defender,
            next_controller_turn: Some(turn),
            first_declaration_reached: true,
        });
    reject(&mut game, Action::FinishAttackers);
}
