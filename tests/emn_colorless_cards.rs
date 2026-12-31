use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pick_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn play_to(game: &mut Game, player: Player, step: Step) {
    for _ in 0..64 {
        if game.state.active == player && game.state.step == step {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach {player:?} {step:?}");
}

fn branch(game: &mut Game, action: Action) {
    let original = game.snapshot();
    let player = game.actor().unwrap();
    let view = game.observe(player);
    let index = view.actions.iter().position(|row| *row == action).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, view.revision, index).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&original).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

fn ordered_clause(game: &mut Game, clause: CastCostClause) {
    let view = game.observe(game.actor().unwrap());
    let clause = view
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: clause as u16,
        },
    );
}

#[test]
fn emerge_uses_the_printed_price_for_each_creature() {
    let prices = [
        ("Abundant Maw", [0, 0, 1, 0, 0, 4]),
        ("Decimator of the Provinces", [0, 0, 0, 0, 3, 4]),
        ("Distended Mindbender", [0, 0, 2, 0, 0, 3]),
        ("Drownyard Behemoth", [0, 1, 0, 0, 0, 5]),
        ("Elder Deep-Fiend", [0, 2, 0, 0, 0, 3]),
        ("It of the Horrid Swarm", [0, 0, 0, 0, 1, 4]),
        ("Lashweed Lurker", [0, 1, 0, 0, 1, 3]),
        ("Mockery of Nature", [0, 0, 0, 0, 1, 5]),
        ("Vexing Scuttler", [0, 1, 0, 0, 0, 4]),
        ("Wretched Gryff", [0, 1, 0, 0, 0, 3]),
    ];
    for (name, payment) in prices {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let donor = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let donor = game.object_ref(donor);
        let action = Action::AnnounceEmerge {
            object: game.object_ref(spell),
            face: CastFace::Normal,
            sacrifice: donor,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        };
        game.state.players[P.index()].mana = payment;
        game.state.players[P.index()].mana[5] -= 1;
        reject(&mut game, action.clone());
        game.state.players[P.index()].mana = payment;
        branch(&mut game, action);
        act(&mut game, Action::BeginOrderedCosts);
        ordered_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        ordered_clause(
            &mut game,
            CastCostClause::OriginSacrificeCreature(Some(donor)),
        );
        assert_eq!(game.object_view(donor.card).zone, Zone::Graveyard, "{name}");
        assert_eq!(game.state.players[P.index()].mana, [0; 6], "{name}");
        assert!(
            game.state
                .stack
                .iter()
                .any(|packet| packet.kind == StackKind::Spell
                    && packet
                        .source_identity()
                        .is_some_and(|(source, _)| source.card == spell)),
            "{name}"
        );
    }
}

#[test]
fn abundant_maw_drains_only_with_its_legal_opponent_target() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Abundant Maw", Zone::Hand);
    cast(&mut game, spell, None);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    pick_target(&mut game, Target::Player(Q));
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, spell), (6, 4));
}

#[test]
fn decimator_buffs_the_live_cohort_before_it_enters() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Decimator of the Provinces", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, ally), (4, 4));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, enemy), (2, 2));
    settle(&mut game);
    assert_eq!(stats(&game, spell), (7, 7));
    assert!(
        game.keywords(spell)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.finish_cleanup();
    assert_eq!(stats(&game, ally), (2, 2));
    assert!(!game.keywords(ally).contains(Keywords::TRAMPLE));
}

#[test]
fn mindbender_chooses_the_two_disjoint_groups_before_discarding() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Distended Mindbender", Zone::Hand);
    let cheap = put(&mut game, Q, "Shock", Zone::Hand);
    let costly = put(&mut game, Q, "Solemn Simulacrum", Zone::Hand);
    let untouchable = put(&mut game, Q, "Forest", Zone::Hand);
    cast(&mut game, spell, None);
    pick_target(&mut game, Target::Player(Q));
    pass_pair(&mut game);
    let choice = |id| Action::ChooseHandCard { object: Some(id) };
    let exact = [cheap, costly, untouchable].map(|id| game.object_ref(id));
    assert!(
        exact
            .iter()
            .all(|object| game.observe(P).known_hand.contains(object))
    );
    reject(&mut game, choice(exact[2]));
    reject(&mut game, choice(exact[1]));
    branch(&mut game, choice(exact[0]));
    assert_eq!(game.object_view(cheap).zone, Zone::Hand);
    branch(&mut game, choice(exact[1]));
    assert_eq!(game.object_view(cheap).zone, Zone::Graveyard);
    assert_eq!(game.object_view(costly).zone, Zone::Graveyard);
    assert_eq!(game.object_view(untouchable).zone, Zone::Hand);
    settle(&mut game);
    assert_eq!(stats(&game, spell), (5, 5));
}

#[test]
fn behemoth_can_flash_in_and_is_hexproof_on_its_entry_turn() {
    let mut game = scenario(Q);
    game.state.step = Step::Upkeep;
    let spell = put(&mut game, P, "Drownyard Behemoth", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 9];
    act(&mut game, Action::Pass);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, spell), (5, 7));
    assert!(game.keywords(spell).contains(Keywords::HEXPROOF));
    play_to(&mut game, P, Step::Upkeep);
    assert!(!game.keywords(spell).contains(Keywords::HEXPROOF));
}

#[test]
fn deep_fiend_flashes_in_and_taps_four_distinct_permanents() {
    let mut game = scenario(Q);
    game.state.step = Step::Upkeep;
    let spell = put(&mut game, P, "Elder Deep-Fiend", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 8];
    let targets = [
        (Q, "Mountain"),
        (P, "Mind Stone"),
        (Q, "Grizzly Bears"),
        (Q, "Pacifism"),
    ]
    .map(|(player, name)| put(&mut game, player, name, Zone::Battlefield));
    let extra = put(&mut game, Q, "Island", Zone::Battlefield);
    game.state.objects[targets[3] as usize].attached_to = Some(game.object_ref(targets[2]));
    act(&mut game, Action::Pass);
    cast(&mut game, spell, None);
    for (index, id) in targets.into_iter().enumerate() {
        let action = Action::ChooseTarget {
            target: Target::Card(id),
        };
        act(&mut game, action.clone());
        if index == 0 {
            reject(&mut game, action);
        }
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pass_pair(&mut game);
    assert!(targets.iter().all(|&card| game.object_view(card).tapped));
    assert!(!game.object_view(extra).tapped);
    settle(&mut game);
    assert_eq!(stats(&game, spell), (5, 6));
}

#[test]
fn horrid_swarm_makes_two_green_insects_as_one_cast_trigger() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "It of the Horrid Swarm", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let insects: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|row| row.zone == Zone::Battlefield && row.controller == P && row.is_token())
        .collect();
    assert_eq!(insects.len(), 2);
    assert!(insects.iter().all(|row| row.name() == "Insect Token"
        && row.colors == 16
        && stats(&game, row.id) == (1, 1)));
    settle(&mut game);
    assert_eq!(stats(&game, spell), (4, 4));
}

#[test]
fn optional_cast_triggers_use_the_exact_target_and_may_decline() {
    for (name, owner, target_name, start, finish, illegal_name) in [
        (
            "Lashweed Lurker",
            Q,
            "Grizzly Bears",
            Zone::Battlefield,
            Zone::Library,
            "Forest",
        ),
        (
            "Mockery of Nature",
            Q,
            "Mind Stone",
            Zone::Battlefield,
            Zone::Graveyard,
            "Bear Cub",
        ),
        (
            "Mockery of Nature",
            Q,
            "Glorious Anthem",
            Zone::Battlefield,
            Zone::Graveyard,
            "Bear Cub",
        ),
        (
            "Vexing Scuttler",
            P,
            "Shock",
            Zone::Graveyard,
            Zone::Hand,
            "Forest",
        ),
        (
            "Vexing Scuttler",
            P,
            "Divination",
            Zone::Graveyard,
            Zone::Hand,
            "Forest",
        ),
    ] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let target = put(&mut game, owner, target_name, start);
        let illegal = put(&mut game, owner, illegal_name, start);
        cast(&mut game, spell, None);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(illegal),
            },
        );
        pick_target(&mut game, Target::Card(target));
        pass_pair(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(target).zone, start);
        branch(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(target).zone, finish);
        if finish == Zone::Library {
            assert_eq!(game.top_library_card(owner), Some(target));
        }
        settle(&mut game);
    }
}

#[test]
fn gryff_draws_on_cast_and_resolves_with_flying() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Wretched Gryff", Zone::Hand);
    let top = put(&mut game, P, "Mountain", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, spell), (3, 4));
    assert!(game.keywords(spell).contains(Keywords::FLYING));
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        pick_target(game, target);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn combat(game: &mut Game, attacker: CardId) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

#[test]
fn cryptolith_mana_loses_two_life_totals_and_aurora_has_its_own_attack_trigger() {
    let mut game = scenario(P);
    let card = put(
        &mut game,
        P,
        "Cryptolith Fragment // Aurora of Emrakul",
        Zone::Hand,
    );
    for player in [P, Q] {
        game.state.players[player.index()].life = 11;
    }
    cast(&mut game, card, None);
    settle(&mut game);
    assert!(game.object_view(card).tapped);
    play_to(&mut game, P, Step::Upkeep);
    assert!(!game.object_view(card).tapped);
    assert_eq!(game.object_view(card).name(), "Cryptolith Fragment");
    let blue = [0, 1, 0, 0, 0, 0];
    choose(&mut game, |action| {
        matches!(action,
        Action::AnnounceMana { card: source, production, .. }
        | Action::ActivateMana { card: source, production, .. }
        if *source == card && *production == blue)
    });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    assert_eq!((life(&game, P), life(&game, Q)), (10, 10));
    assert_eq!(game.state.players[P.index()].mana, blue);
    assert!(game.state.stack.is_empty());
    play_to(&mut game, Q, Step::Upkeep);
    assert_eq!(game.object_view(card).name(), "Cryptolith Fragment");
    play_to(&mut game, P, Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.object_view(card).name(), "Aurora of Emrakul");
    assert_eq!(stats(&game, card), (1, 4));
    assert!(
        game.keywords(card)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
    combat(&mut game, card);
    pass_pair(&mut game);
    assert_eq!((life(&game, P), life(&game, Q)), (10, 7));
}

#[test]
fn cryptolith_checks_both_life_totals_again_before_transforming() {
    let mut game = scenario(P);
    let source = put(
        &mut game,
        P,
        "Cryptolith Fragment // Aurora of Emrakul",
        Zone::Battlefield,
    );
    let gain = put(&mut game, Q, "Revitalize", Zone::Hand);
    game.state.players[P.index()].life = 10;
    game.state.players[Q.index()].life = 10;
    game.state.players[Q.index()].mana = [1, 0, 0, 0, 0, 1];
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::Pass);
    cast(&mut game, gain, None);
    settle(&mut game);
    assert_eq!(life(&game, Q), 13);
    assert_eq!(game.object_view(source).name(), "Cryptolith Fragment");
}

#[test]
fn emrakul_counts_types_then_controls_the_next_actual_turn_and_grants_a_follow_up() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Emrakul, the Promised End", Zone::Hand);
    for name in ["Forest", "Shock", "Divination", "Grizzly Bears", "Bear Cub"] {
        put(&mut game, P, name, Zone::Graveyard);
    }
    put(&mut game, Q, "Mind Stone", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 8];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[P.index()].mana[5] = 9;
    game.state.players[Q.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, spell, None);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    pick_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(stats(&game, spell), (13, 13));
    assert!(
        game.keywords(spell)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    let mut answer = game.clone();
    if answer.actor() == Some(P) {
        act(&mut answer, Action::Pass);
    }
    act(&mut answer, Action::AnnounceCast { card: shock });
    reject(
        &mut answer,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    play_to(&mut game, Q, Step::Upkeep);
    assert_eq!(game.semantic_actor(), Some(Q));
    assert_eq!(game.actor(), Some(P));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    play_to(&mut game, Q, Step::Upkeep);
    assert_eq!(game.semantic_actor(), Some(Q));
    assert_eq!(game.actor(), Some(Q));
}

const PRIVATE_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileLibraryTopFaceDownPlay {
            library: PlayerSet::Controller,
            beneficiary: PlayerSet::Controller,
            amount: 2,
            spend_any_mana: false,
        }],
    ),
    ..CardRules::EMPTY
};

const PROCESS_TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayProcessExiled { amount: 2, skip: 1 },
            Instruction::gain_life(5),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_controlled_player_cannot_see_the_processors_private_menu() {
    let exile = Card::from_name("Opt").unwrap();
    let process = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(exile, &PRIVATE_EXILE), (process, &PROCESS_TWO)]);
    let mut game = scenario(Q);
    let exile = spawn(&mut game, Q, exile, Zone::Hand);
    let process = spawn(&mut game, P, process, Zone::Hand);
    let emrakul = put(&mut game, Q, "Emrakul, the Promised End", Zone::Hand);
    let hidden_ids: Vec<_> = game.state.players[Q.index()]
        .library
        .iter()
        .rev()
        .copied()
        .take(2)
        .collect();
    cast(&mut game, exile, None);
    settle(&mut game);
    let mut hidden: Vec<_> = hidden_ids.iter().map(|&id| game.object_ref(id)).collect();
    hidden.sort_by_key(|object| object.card);
    cast(&mut game, emrakul, None);
    pick_target(&mut game, Target::Player(P));
    settle(&mut game);
    play_to(&mut game, P, Step::Main1);
    assert_eq!(game.semantic_actor(), Some(P));
    assert_eq!(game.actor(), Some(Q));
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
    cast(&mut game, process, None);
    pass_pair(&mut game);

    let controlled = game.observe(P);
    assert!(controlled.processor_choice.is_none());
    assert!(
        controlled
            .objects
            .iter()
            .all(|object| !hidden.contains(&object.reference))
    );
    assert!(
        controlled
            .actions
            .iter()
            .all(|action| !matches!(action, Action::ProcessExiledCard { .. }))
    );
    let controller = game.observe(Q).processor_choice.unwrap();
    assert_eq!(controller.cards, hidden);
    assert!(controller.piles.is_empty());
    for object in hidden {
        let action = Action::ProcessExiledCard { object };
        let before = game.snapshot();
        assert_eq!(game.apply(P, action.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), before);
        branch(&mut game, action);
    }
    assert_eq!(life(&game, P), 25);
    for card in hidden_ids {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn processor_hidden_pile_view_and_payment_have_linear_work_allowances() {
    let process = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(process, &PROCESS_TWO)]);
    for width in [128, 256] {
        let mut game = scenario(P);
        let cards: Vec<_> = (0..width)
            .map(|_| {
                let card = spawn(&mut game, Q, Card::Forest, Zone::Exile);
                game.object_ref(card)
            })
            .collect();
        for &object in cards.iter().rev() {
            game.remember_face_down_exile(object, 0, None);
        }
        game.group_face_down_exiles(cards[..3].iter().copied());
        let process = spawn(&mut game, P, process, Zone::Hand);
        cast(&mut game, process, None);
        pass_pair(&mut game);

        let budget = 48 * width + 4096;
        Game::limit_next_legality_check(budget);
        let view = game
            .check_work(|| game.observe(P))
            .expect("linear observation budget");
        let choice = view.processor_choice.unwrap();
        assert!(choice.cards.is_empty());
        assert_eq!(choice.piles.len(), width - 2);
        assert!(choice.piles.is_sorted_by_key(|pile| pile.pile));
        let group = *choice.piles.last().unwrap();
        assert_eq!(group.remaining, 3);
        let action = Action::ProcessExiledPile { pile: group.pile };
        act(&mut game, action.clone());

        let mut raw = game.clone();
        Game::limit_next_legality_check(budget);
        assert_eq!(
            game.check_work(|| raw.apply(P, action.clone())),
            Some(Ok(()))
        );
        branch(&mut game, action);
        assert_eq!(raw.snapshot(), game.snapshot());
        assert_eq!(life(&game, P), 25);
        let processed = cards[..3]
            .iter()
            .filter(|object| game.object_view(object.card).zone == Zone::Graveyard)
            .count();
        assert_eq!(processed, 2);
    }
}

#[test]
fn scourge_returns_from_exile_after_an_opponents_exact_target_event() {
    let mut game = scenario(P);
    let scourge = put(&mut game, P, "Eternal Scourge", Zone::Battlefield);
    let its_own = put(&mut game, P, "Shock", Zone::Hand);
    let enemy = put(&mut game, Q, "Shock", Zone::Hand);
    game.state.players[Q.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, its_own, Some(Target::Card(scourge)));
    settle(&mut game);
    assert_eq!(game.object_view(scourge).zone, Zone::Battlefield);
    act(&mut game, Action::Pass);
    cast(&mut game, enemy, Some(Target::Card(scourge)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(scourge).zone, Zone::Exile);
    settle(&mut game);
    let mut opponent_turn = game.clone();
    play_to(&mut opponent_turn, Q, Step::Main1);
    opponent_turn.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut opponent_turn, Action::AnnounceExile { card: scourge });
    assert_eq!((game.actor(), game.state.step), (Some(P), Step::Main1));
    act(&mut game, Action::AnnounceExile { card: scourge });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(scourge).zone, Zone::Battlefield);
    assert_eq!(stats(&game, scourge), (3, 3));
}

#[test]
fn scarecrow_taxes_only_creature_spells_its_controller_casts() {
    for payer in [P, Q] {
        let mut game = scenario(payer);
        let source = put(&mut game, P, "Geist-Fueled Scarecrow", Zone::Battlefield);
        let creature = put(&mut game, payer, "Grizzly Bears", Zone::Hand);
        let shock = put(&mut game, payer, "Shock", Zone::Hand);
        assert_eq!(stats(&game, source), (4, 4));
        game.state.players[payer.index()].mana = [0, 0, 0, 0, 1, 1];
        let action = Action::AnnounceCast { card: creature };
        if payer == P {
            reject(&mut game, action.clone());
            game.state.players[payer.index()].mana[5] += 1;
        }
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        game.state.players[payer.index()].mana = [0, 0, 0, 1, 0, 0];
        cast(&mut game, shock, Some(Target::Player(payer.other())));
        settle(&mut game);
        assert_eq!(life(&game, payer.other()), 18);
    }
}

#[test]
fn prototype_needs_either_hand_empty_to_attack_or_block() {
    for (own, opposing) in [(true, false), (false, true), (true, true)] {
        let mut game = scenario(P);
        for (player, held) in [(P, own), (Q, opposing)] {
            if held {
                put(&mut game, player, "Forest", Zone::Hand);
            }
        }
        let friendly = put(&mut game, P, "Lupine Prototype", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Lupine Prototype", Zone::Battlefield);
        let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        assert_eq!(stats(&game, friendly), (5, 5));
        game.begin_step(Step::BeginCombat);
        game.give_priority();
        pass_pair(&mut game);
        let allowed = !(own && opposing);
        assert_eq!(
            game.legal_actions()
                .contains(&Action::Attack { card: friendly }),
            allowed
        );
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        let action = Action::Block {
            attacker,
            blocker: enemy,
        };
        assert_eq!(game.legal_actions().contains(&action), allowed);
        if allowed {
            branch(&mut game, action);
        } else {
            reject(&mut game, action);
        }
    }
}

#[test]
fn cleaver_pumps_its_bearer_and_requires_a_legal_eldrazi_blocker() {
    let mut game = scenario(P);
    let equipment = put(&mut game, P, "Slayer's Cleaver", Zone::Battlefield);
    let bearer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let eldrazi = put(&mut game, Q, "Kozilek's Predator", Zone::Battlefield);
    activate(&mut game, equipment, 0, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (5, 3));
    combat(&mut game, bearer);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            attacker: bearer,
            blocker: other,
        },
    );
    reject(&mut game, Action::FinishBlockers);
    branch(
        &mut game,
        Action::Block {
            attacker: bearer,
            blocker: eldrazi,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks.len(), 2);
}
