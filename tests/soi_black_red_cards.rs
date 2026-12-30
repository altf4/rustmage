//! Shadows over Innistrad black and red spell, permanent, and transform scenarios.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn soi(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(g, owner, Card::from_name(name).unwrap(), zone)
}

fn permanent(g: &mut Game, name: &str) -> CardId {
    soi(g, P, name, Zone::Battlefield)
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let id = soi(g, P, name, Zone::Hand);
    cast(g, id, target);
    id
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn step(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}

fn targets(g: &mut Game, targets: &[Target]) {
    for &target in targets {
        act(g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn materials(g: &mut Game, ids: &[CardId]) {
    let mut paid = 0;
    for _ in 0..20 {
        if g.state.announcing.is_none() {
            assert_eq!(paid, ids.len());
            return;
        }
        if matches!(g.state.pending, Pending::AdditionalCost { .. }) {
            let object = g.object_ref(ids[paid]);
            assert!(
                g.observe(g.actor().unwrap().other())
                    .additional_cost
                    .is_none()
            );
            act(g, Action::ChooseAdditionalCost { object });
            paid += 1;
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::BeginOrderedCosts
                        | Action::ChooseCastCost { .. }
                        | Action::PayCosts { .. }
                )
            });
        }
    }
    panic!("unresolved costs {:?}", g.state.pending);
}

fn branch(g: &mut Game, action: Action) {
    let p = g.actor().unwrap();
    let before = g.snapshot();
    let mut indexed = scenario(p.other());
    indexed.restore(&before).unwrap();
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

fn begin_madness(g: &mut Game, card: CardId, payment: Mana) {
    let outlet = put(g, P, "Olivia's Dragoon", Zone::Battlefield);
    act(g, activation(outlet));
    materials(g, &[card]);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    g.state.players[0].mana = payment;
    passes(g);
    let object = g.object_ref(card);
    act(
        g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
}

fn finish_madness(g: &mut Game, payment: Mana) {
    act(g, Action::PayCosts { payment });
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(g, Action::FinishResolutionCasts);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(g);
}

fn madness(g: &mut Game, name: &str, payment: Mana, subjects: &[Target]) -> CardId {
    let card = soi(g, P, name, Zone::Hand);
    begin_madness(g, card, payment);
    targets(g, subjects);
    finish_madness(g, payment);
    card
}

fn attackers(g: &mut Game, attackers: &[CardId]) {
    step(g, Step::BeginCombat);
    passes(g);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn order(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("unexpected number of triggers");
}

fn tokens(g: &Game, index: u16) -> Vec<CardId> {
    g.controlled_token_ids(P)
        .filter(|&id| g.object_view(id).card == Card::from_catalogue_id(index))
        .collect()
}

#[test]
fn witch_discounts_an_opposing_spell_then_curses_only_its_target() {
    let mut g = scenario(P);
    let witch = soi(&mut g, Q, "Accursed Witch", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let strike = put(&mut g, P, "Lightning Strike", Zone::Hand);
    let red = [0, 0, 0, 1, 0, 0];
    g.state.players[0].mana = red;
    act(&mut g, Action::AnnounceCast { card: strike });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    targets(&mut g, &[Target::Card(witch)]);
    act(&mut g, Action::PayCosts { payment: red });
    passes(&mut g);
    assert_eq!(g.object_view(witch).zone, Zone::Graveyard);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    targets(&mut g, &[Target::Player(P)]);
    let mut stale = g.clone();
    stale.move_object(witch, Zone::Hand);
    stale.move_object(witch, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(witch).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(witch).name(), "Infectious Curse");
    assert_eq!(g.object_view(witch).attached_to_player, Some(P));
    step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (19, 21));
    act(&mut g, Action::Pass);
    let response = put(&mut g, Q, "Lightning Strike", Zone::Hand);
    g.state.players[1].mana = red;
    act(&mut g, Action::AnnounceCast { card: response });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    targets(&mut g, &[Target::Player(P)]);
    act(&mut g, Action::PayCosts { payment: red });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 16);
}

#[test]
fn visitor_checks_the_active_hand_twice_and_only_its_controller_draws() {
    let mut g = scenario(P);
    let visitor = madness(&mut g, "Asylum Visitor", [0, 0, 1, 0, 0, 1], &[]);
    assert_eq!(stats(&g, visitor), (3, 1));
    step(&mut g, Step::Upkeep);
    let mut changed = g.clone();
    put(&mut changed, P, "Shock", Zone::Hand);
    settle(&mut changed);
    assert_eq!(changed.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.finish_cleanup();
    g.prepare_triggers();
    assert_eq!(g.state.active, Q);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn judgment_divides_its_actual_price_and_preserves_each_binding() {
    for value in [None, Some(0), Some(3)] {
        let mut g = scenario(P);
        let body = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = soi(&mut g, P, "Avacyn's Judgment", Zone::Hand);
        let payment = [0, 0, 0, 1, 0, value.unwrap_or(1)];
        if let Some(x) = value {
            begin_madness(&mut g, card, payment);
            reject(&mut g, Action::ChooseX { value: x + 1 });
            branch(&mut g, Action::ChooseX { value: x });
        } else {
            act(&mut g, Action::AnnounceCast { card });
        }
        if value == Some(0) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(body),
                },
            );
            finish_madness(&mut g, payment);
            assert_eq!(g.state.players[1].life, 20);
            continue;
        }
        let mut no_targets = g.clone();
        targets(&mut no_targets, &[]);
        pay(&mut no_targets);
        targets(&mut g, &[Target::Player(Q), Target::Card(body)]);
        let total = value.unwrap_or(2);
        reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
        if g.legal_actions()
            .contains(&Action::AllocateTargetAmount { amount: 1 })
        {
            act(&mut g, Action::AllocateTargetAmount { amount: 1 });
            act(
                &mut g,
                Action::AllocateTargetAmount {
                    amount: u64::from(total - 1),
                },
            );
        }
        act(&mut g, Action::PayCosts { payment });
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        assert_eq!(g.state.stack.last().unwrap().mana_value(), 2);
        let mut moved = g.clone();
        moved.move_object(body, Zone::Hand);
        settle(&mut moved);
        assert_eq!(moved.state.players[1].life, 19);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 19);
        assert_eq!(g.object_view(body).damage, i128::from(total - 1));
    }
}

#[test]
fn scenes_grants_skulk_live_and_bolsters_only_the_resolving_team() {
    let mut g = scenario(P);
    let scenes = permanent(&mut g, "Behind the Scenes");
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut g, activation(scenes));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 4];
    act(&mut g, activation(scenes));
    pay(&mut g);
    settle(&mut g);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, bear), (3, 3));
    assert_eq!(stats(&g, late), (2, 2));
    assert_eq!(stats(&g, enemy), (2, 2));
    for id in [bear, late, enemy] {
        assert_eq!(g.keywords(id).contains(Keywords::SKULK), id != enemy);
    }
    g.move_object(scenes, Zone::Graveyard);
    assert!(!g.keywords(bear).contains(Keywords::SKULK));
    g.finish_cleanup();
    g.prepare_triggers();
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn beyond_discards_first_and_requires_three_unrevealed_selections() {
    let mut g = scenario(P);
    let old = ["Shock", "Swamp"].map(|n| put(&mut g, P, n, Zone::Hand));
    let selected = ["Hill Giant", "Island", "Shock"].map(|n| put(&mut g, P, n, Zone::Library));
    let rng = g.state.rng;
    play(&mut g, "Behold the Beyond", None);
    passes(&mut g);
    for card in old {
        act(&mut g, Action::Discard { card });
    }
    for id in old {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.observe(Q).search_choice.is_none());
    for card in selected {
        reject(&mut g, Action::FinishSearch);
        branch(&mut g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    for id in selected {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(!g.observe(Q).known_hand.contains(&g.object_ref(id)));
    }
    assert_ne!(g.state.rng, rng);
}

#[test]
fn rain_paid_by_madness_shrinks_both_boards_until_cleanup() {
    let mut g = scenario(P);
    let allied = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    madness(&mut g, "Biting Rain", [0, 0, 1, 0, 0, 2], &[]);
    assert_eq!(g.object_view(allied).zone, Zone::Graveyard);
    assert_eq!(stats(&g, opposing), (1, 1));
    g.finish_cleanup();
    g.prepare_triggers();
    assert_eq!(stats(&g, opposing), (3, 3));
}

#[test]
fn rider_grants_trample_and_power_only_to_friendly_attackers() {
    let mut g = scenario(Q);
    let rider = permanent(&mut g, "Breakneck Rider");
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(rider).name(), "Neck Breaker");
    assert_eq!(stats(&g, rider), (4, 3));
    attackers(&mut g, &[rider, bear]);
    assert_eq!(stats(&g, rider), (5, 3));
    assert_eq!(stats(&g, bear), (3, 2));
    assert_eq!(stats(&g, idle), (2, 2));
    for id in [rider, bear, idle] {
        assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), id != idle);
    }
}

#[test]
fn burn_removes_indestructible_and_exiles_only_on_positive_damage() {
    for x in [0, 1, 2] {
        let mut g = scenario(P);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.grant_keyword_effects(&[bear], g.object_ref(bear), Keywords::INDESTRUCTIBLE);
        let card = soi(&mut g, P, "Burn from Within", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: x });
        targets(&mut g, &[Target::Card(bear)]);
        pay(&mut g);
        settle(&mut g);
        if x < 2 {
            assert_eq!(g.keywords(bear).contains(Keywords::INDESTRUCTIBLE), x == 0);
            g.move_object(bear, Zone::Graveyard);
        }
        assert_eq!(
            g.object_view(bear).zone,
            if x == 0 { Zone::Graveyard } else { Zone::Exile }
        );
    }
}

#[test]
fn bloodline_pays_one_and_discards_for_a_single_lifelinking_knight_per_turn() {
    let mut g = scenario(P);
    let call = permanent(&mut g, "Call the Bloodline");
    reject(&mut g, activation(call));
    let discard = put(&mut g, P, "Island", Zone::Hand);
    put(&mut g, P, "Forest", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activation(call));
    materials(&mut g, &[discard]);
    assert_eq!(g.state.players[0].mana[5], 1);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    reject(&mut g, activation(call));
    settle(&mut g);
    let knights = tokens(&g, 18254);
    assert_eq!(knights.len(), 1);
    let knight = knights[0];
    assert_eq!(stats(&g, knight), (1, 1));
    assert_eq!(g.object_view(knight).colors, colors::BLACK);
    assert!(g.has_subtype(knight, "Vampire") && g.has_subtype(knight, "Knight"));
    assert!(g.keywords(knight).contains(Keywords::LIFELINK));
    g.finish_cleanup();
    g.prepare_triggers();
    act(&mut g, Action::Pass);
    g.state.players[0].mana[5] = 1;
    assert!(g.legal_actions().contains(&activation(call)));
}

#[test]
fn dread_compares_private_discards_once_even_with_two_common_types() {
    let mut g = scenario(P);
    permanent(&mut g, "Creeping Dread");
    let artifact = put(&mut g, P, "Wicker Witch", Zone::Hand);
    let land = put(&mut g, P, "Forest", Zone::Hand);
    let opponent = put(&mut g, Q, "Gingerbrute", Zone::Hand);
    put(&mut g, Q, "Shock", Zone::Hand);
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    for (card, life) in [(artifact, 17), (land, 20)] {
        let mut choice = g.clone();
        branch(&mut choice, Action::Discard { card });
        assert_eq!(choice.actor(), Some(Q));
        assert!(choice.observe(Q).effect_discards.is_empty());
        assert_eq!(choice.object_view(card).zone, Zone::Hand);
        act(&mut choice, Action::Discard { card: opponent });
        settle(&mut choice);
        for id in [card, opponent] {
            assert_eq!(choice.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(choice.state.players[0].life, 20);
        assert_eq!(choice.state.players[1].life, life);
    }
}

#[test]
fn both_devil_spells_create_the_printed_number_and_each_token_has_its_death_trigger() {
    for (name, count) in [("Dance with Devils", 2), ("Devils' Playground", 4)] {
        let mut g = scenario(P);
        play(&mut g, name, None);
        settle(&mut g);
        let devils = tokens(&g, 7236);
        assert_eq!(devils.len(), count);
        for devil in devils {
            assert_eq!(stats(&g, devil), (1, 1));
            assert_eq!(g.object_view(devil).colors, colors::RED);
            assert!(g.has_subtype(devil, "Devil"));
            g.move_object(devil, Zone::Graveyard);
            g.state_based_actions();
            g.prepare_triggers();
            targets(&mut g, &[Target::Player(Q)]);
            settle(&mut g);
        }
        assert_eq!(g.state.players[1].life, 20 - count as i128);
    }
}

#[test]
fn colossus_counts_only_its_owners_graveyard_then_observes_zombie_spells_on_cast() {
    let mut g = scenario(P);
    put(&mut g, Q, "Walking Corpse", Zone::Graveyard);
    put(&mut g, P, "Bear Cub", Zone::Graveyard);
    for _ in 0..2 {
        put(&mut g, P, "Walking Corpse", Zone::Graveyard);
    }
    let colossus = play(&mut g, "Diregraf Colossus", None);
    settle(&mut g);
    assert_eq!(g.counter_count(colossus, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, colossus), (4, 4));
    let body = put(&mut g, P, "Walking Corpse", Zone::Hand);
    cast(&mut g, body, None);
    passes(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Stack);
    let generated = tokens(&g, 5258);
    assert_eq!(generated.len(), 1);
    assert!(g.object_view(generated[0]).tapped);
    assert_eq!(stats(&g, generated[0]), (2, 2));
    settle(&mut g);
    assert_eq!(tokens(&g, 5258).len(), 1);

    // Both cards are still in the graveyard as each replacement is applied.
    let mut g = scenario(P);
    let pair = [(); 2].map(|_| soi(&mut g, P, "Diregraf Colossus", Zone::Graveyard));
    let spell = soi(&mut g, P, "Ever After", Zone::Hand);
    announce(&mut g, spell, &pair.map(Target::Card));
    resolve_ever_after(&mut g);
    for id in pair {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 2);
        assert_eq!(stats(&g, id), (4, 4));
    }
    assert!(tokens(&g, 5258).is_empty());
}

#[test]
fn dissension_requires_two_distinct_blockers_to_fight() {
    let mut g = scenario(P);
    let attackers_pair = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let blockers = ["Bear Cub", "Hill Giant"].map(|n| put(&mut g, Q, n, Zone::Battlefield));
    let card = soi(&mut g, P, "Dissension in the Ranks", Zone::Hand);
    attackers(&mut g, &attackers_pair);
    passes(&mut g);
    for (attacker, blocker) in attackers_pair.into_iter().zip(blockers) {
        act(&mut g, Action::Block { attacker, blocker });
    }
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [0, 0, 0, 2, 0, 3];
    act(&mut g, Action::AnnounceCast { card });
    let first = Action::ChooseTarget {
        target: Target::Card(blockers[0]),
    };
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(attackers_pair[0]),
        },
    );
    act(&mut g, first.clone());
    reject(&mut g, first);
    targets(&mut g, &[Target::Card(blockers[1])]);
    pay(&mut g);
    let mut moved = g.clone();
    moved.move_object(blockers[0], Zone::Hand);
    settle(&mut moved);
    assert_eq!(moved.object_view(blockers[1]).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(blockers[0]).zone, Zone::Graveyard);
    assert_eq!(g.object_view(blockers[1]).damage, 2);
}

#[test]
fn tormentor_becomes_unblockable_and_can_pay_before_combat_damage() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Elusive Tormentor");
    let id = g.object_ref(source);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let discard = put(&mut g, P, "Forest", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activation(source));
    materials(&mut g, &[discard]);
    settle(&mut g);
    assert_eq!(g.object_view(source).name(), "Insidious Mist");
    assert_eq!(stats(&g, source), (0, 1));
    assert!(
        g.keywords(source).contains(
            Keywords::CANT_BLOCK
                .union(Keywords::CANT_BE_BLOCKED)
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HEXPROOF)
        )
    );
    attackers(&mut g, &[source]);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: source,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    let payment = [0, 0, 1, 0, 0, 2];
    g.state.players[0].mana = payment;
    passes(&mut g);
    let mut refused = g.clone();
    act(&mut refused, Action::DeclineResolutionMana);
    assert_eq!(stats(&refused, source), (0, 1));
    act(&mut g, Action::PayResolutionMana { payment });
    assert_eq!(g.object_ref(source), id);
    assert_eq!(stats(&g, source), (4, 4));
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 16);
}

fn resolve_ever_after(g: &mut Game) {
    passes(g);
    while matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
        choose(g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
    settle(g);
}

#[test]
fn ever_after_preserves_colors_and_types_and_puts_itself_on_the_bottom() {
    for count in 0..=2 {
        let mut g = scenario(P);
        let ids = ["Bear Cub", "Hill Giant"].map(|n| put(&mut g, P, n, Zone::Graveyard));
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
        let card = soi(&mut g, P, "Ever After", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        targets(
            &mut g,
            &ids[..count]
                .iter()
                .copied()
                .map(Target::Card)
                .collect::<Vec<_>>(),
        );
        pay(&mut g);
        resolve_ever_after(&mut g);
        assert_eq!(g.state.players[0].library[0], card);
        for (i, id) in ids.into_iter().enumerate() {
            assert_eq!(g.on_battlefield(id), i < count);
            if i < count {
                assert!(g.has_subtype(id, "Zombie"));
                assert!(g.has_subtype(id, ["Bear", "Giant"][i]));
                assert_eq!(
                    g.object_view(id).colors,
                    [colors::GREEN, colors::RED][i] | colors::BLACK
                );
            }
        }
    }
}

#[test]
fn gorger_grants_its_printed_colored_price_only_to_owned_vampire_creatures() {
    let mut g = scenario(P);
    permanent(&mut g, "Falkenrath Gorger");
    let vampire = madness(&mut g, "Vampire Noble", [0, 0, 1, 0, 0, 2], &[]);
    assert!(g.on_battlefield(vampire));
    let outlet = put(&mut g, P, "Olivia's Dragoon", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Hand);
    act(&mut g, activation(outlet));
    materials(&mut g, &[other]);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn gorger_keeps_vampires_out_of_abilityless_searches_in_both_zones() {
    for zone in [Zone::Library, Zone::Graveyard] {
        let mut g = scenario(P);
        permanent(&mut g, "Falkenrath Gorger");
        let vampire = soi(&mut g, P, "Vampire Noble", zone);
        let vanilla = put(&mut g, P, "Bear Cub", zone);
        play(&mut g, "Fang-Druid Summoner", None);
        passes(&mut g);
        passes(&mut g);
        act(
            &mut g,
            Action::ChooseSearchZones {
                library: zone == Zone::Library,
                graveyard: zone == Zone::Graveyard,
            },
        );
        assert!(g.observe(Q).zone_search.unwrap().cards.is_none());
        let invalid = Action::ChooseSearch { card: vampire };
        assert!(!g.legal_actions().contains(&invalid));
        reject(&mut g, invalid);
        branch(&mut g, Action::ChooseSearch { card: vanilla });
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(g.object_view(vanilla).zone, Zone::Hand);
        assert_eq!(g.object_view(vampire).zone, zone);
    }
}

#[test]
fn gorger_prevents_only_the_abilityless_target_for_rise_from_the_wreck() {
    let mut g = scenario(P);
    permanent(&mut g, "Falkenrath Gorger");
    let vampire = soi(&mut g, P, "Vampire Noble", Zone::Graveyard);
    let other = soi(&mut g, Q, "Vampire Noble", Zone::Graveyard);
    let in_play = permanent(&mut g, "Vampire Noble");
    assert!(!g.object_has_rules_abilities(other));
    assert!(!g.object_has_rules_abilities(in_play));
    let mount = put(&mut g, P, "Alacrian Jaguar", Zone::Graveyard);
    let vehicle = put(&mut g, P, "Cultivator's Caravan", Zone::Graveyard);
    let vanilla = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let card = put(&mut g, P, "Rise from the Wreck", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    for id in [vampire, mount, vehicle] {
        act(&mut g, target(id));
    }
    reject(&mut g, target(vampire));
    branch(&mut g, target(vanilla));
    pay(&mut g);
    settle(&mut g);
    for id in [vampire, mount, vehicle, vanilla] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn angel_can_retaliate_for_each_opposing_hit_even_if_another_permanent_was_damaged() {
    let mut g = scenario(P);
    permanent(&mut g, "Flameblade Angel");
    let dealer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(dealer),
        target: Target::Player(P),
        amount: 2,
        preventable: true,
        combat: false,
    }]);
    assert!(!g.advance_replacements(false));
    g.state_based_actions();
    g.prepare_triggers();
    g.change_controller(g.object_ref(dealer), P);
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 17);
    assert_eq!(g.state.players[1].life, 20);

    for hit_player in [true, false] {
        let mut g = scenario(Q);
        let angel = permanent(&mut g, "Flameblade Angel");
        assert!(g.keywords(angel).contains(Keywords::FLYING));
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, Q, "Shock", Zone::Hand);
        cast(
            &mut g,
            spell,
            Some(if hit_player {
                Target::Player(P)
            } else {
                Target::Card(ally)
            }),
        );
        passes(&mut g);
        passes(&mut g);
        for accept in [true, false] {
            let mut b = g.clone();
            act(&mut b, Action::ChooseOptional { accept });
            settle(&mut b);
            assert_eq!(b.state.players[1].life, 20 - i128::from(accept));
        }
    }
}

#[test]
fn floorboards_uses_three_or_the_actual_paid_x_for_zombies_and_life() {
    for value in [None, Some(0), Some(2)] {
        let mut g = scenario(P);
        let card = soi(&mut g, P, "From Under the Floorboards", Zone::Hand);
        if let Some(value) = value {
            let payment = [0, 0, 2, 0, 0, value];
            begin_madness(&mut g, card, payment);
            reject(&mut g, Action::ChooseX { value: value + 1 });
            act(&mut g, Action::ChooseX { value });
            finish_madness(&mut g, payment);
        } else {
            cast(&mut g, card, None);
            settle(&mut g);
        }
        let count = value.unwrap_or(3);
        assert_eq!(g.state.players[0].life, 20 + i128::from(count));
        let zombies = tokens(&g, 5258);
        assert_eq!(zombies.len(), count as usize);
        for id in zombies {
            assert!(g.object_view(id).tapped);
            assert_eq!(stats(&g, id), (2, 2));
            assert_eq!(g.object_view(id).colors, colors::BLACK);
            assert!(g.has_subtype(id, "Zombie"));
        }
    }
}

#[test]
fn red_werewolves_track_last_turn_spells_in_both_directions() {
    for (front, back, initial, changed, haste, menace) in [
        (
            "Breakneck Rider",
            "Neck Breaker",
            (3, 3),
            (4, 3),
            false,
            false,
        ),
        (
            "Convicted Killer",
            "Branded Howler",
            (2, 2),
            (4, 4),
            false,
            false,
        ),
        (
            "Gatstaf Arsonists",
            "Gatstaf Ravagers",
            (5, 4),
            (6, 5),
            false,
            true,
        ),
        (
            "Geier Reach Bandit",
            "Vildin-Pack Alpha",
            (3, 2),
            (4, 3),
            true,
            false,
        ),
        (
            "Kessig Forgemaster",
            "Flameheart Werewolf",
            (2, 1),
            (3, 2),
            false,
            false,
        ),
        (
            "Village Messenger",
            "Moonrise Intruder",
            (1, 1),
            (2, 2),
            true,
            true,
        ),
    ] {
        let mut g = scenario(P);
        let wolf = permanent(&mut g, front);
        let id = g.object_ref(wolf);
        assert_eq!(stats(&g, wolf), initial);
        assert_eq!(g.keywords(wolf).contains(Keywords::HASTE), haste);
        g.finish_cleanup();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.object_view(wolf).name(), back);
        assert_eq!(stats(&g, wolf), changed);
        assert_eq!(g.keywords(wolf).contains(Keywords::MENACE), menace);
        assert!(!g.keywords(wolf).contains(Keywords::HASTE));
        step(&mut g, Step::Main1);
        g.state.players[1].mana = [8; 6];
        for _ in 0..2 {
            let spell = put(&mut g, Q, "Shock", Zone::Hand);
            cast(&mut g, spell, Some(Target::Player(P)));
            settle(&mut g);
        }
        g.finish_cleanup();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.object_ref(wolf), id);
        assert_eq!(stats(&g, wolf), initial);
        assert_eq!(g.object_view(wolf).name(), front);
    }
}

#[test]
fn alpha_can_transform_an_exact_new_werewolf_without_targeting() {
    let mut g = scenario(Q);
    let alpha = permanent(&mut g, "Geier Reach Bandit");
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(alpha).name(), "Vildin-Pack Alpha");
    step(&mut g, Step::Main1);
    g.state.players[0].mana = [8; 6];
    let entrant = play(&mut g, "Convicted Killer", None);
    passes(&mut g);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(entrant).name(), "Convicted Killer");
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(entrant).name(), "Branded Howler");
}

fn delirium(g: &mut Game) -> CardId {
    for n in ["Forest", "Bear Cub", "Divination"] {
        put(g, P, n, Zone::Graveyard);
    }
    put(g, P, "Shock", Zone::Graveyard)
}

#[test]
fn geistblast_exiles_from_graveyard_and_lets_its_owner_retarget_the_copy() {
    let mut g = scenario(P);
    let blast = play(&mut g, "Geistblast", Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    reject(&mut g, activation(blast));
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let body = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(Q)));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    act(&mut g, activation(blast));
    targets(&mut g, &[Target::Spell(spell)]);
    materials(&mut g, &[]);
    assert_eq!(g.object_view(blast).zone, Zone::Exile);
    passes(&mut g);
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(body),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn ghoulsteed_requires_two_distinct_cards_and_returns_tapped() {
    let mut g = scenario(P);
    let horse = soi(&mut g, P, "Ghoulsteed", Zone::Graveyard);
    let first = put(&mut g, P, "Mountain", Zone::Hand);
    reject(&mut g, activation(horse));
    let second = put(&mut g, P, "Island", Zone::Hand);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    act(&mut g, activation(horse));
    materials(&mut g, &[first, second]);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    settle(&mut g);
    assert!(g.on_battlefield(horse) && g.object_view(horse).tapped);
    assert_eq!(stats(&g, horse), (4, 4));
}

#[test]
fn fiend_and_collector_recheck_only_their_controllers_delirium() {
    for fiend in [true, false] {
        let mut g = scenario(P);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let allied = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        play(
            &mut g,
            if fiend {
                "Gibbering Fiend"
            } else {
                "Tooth Collector"
            },
            None,
        );
        if !fiend {
            passes(&mut g);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(allied),
                },
            );
            targets(&mut g, &[Target::Card(enemy)]);
        }
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if fiend { 19 } else { 20 });
        assert_eq!(stats(&g, enemy), if fiend { (3, 3) } else { (2, 2) });
        let mut no = g.clone();
        no.finish_cleanup();
        no.prepare_triggers();
        assert!(no.state.stack.is_empty());
        let fourth = delirium(&mut g);
        g.finish_cleanup();
        g.prepare_triggers();
        if !fiend {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(allied),
                },
            );
            targets(&mut g, &[Target::Card(enemy)]);
        }
        let mut changed = g.clone();
        changed.move_object(fourth, Zone::Exile);
        settle(&mut changed);
        assert_eq!(stats(&changed, enemy), (3, 3));
        assert_eq!(changed.state.players[1].life, if fiend { 19 } else { 20 });
        settle(&mut g);
        assert_eq!(stats(&g, enemy), if fiend { (3, 3) } else { (2, 2) });
        assert_eq!(g.state.players[1].life, if fiend { 18 } else { 20 });
    }
}

#[test]
fn castigator_doubles_only_hits_to_itself_and_its_controller() {
    let mut g = scenario(Q);
    let angel = permanent(&mut g, "Goldnight Castigator");
    assert!(
        g.keywords(angel)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    for target in [Target::Card(angel), Target::Player(P), Target::Card(ally)] {
        let shock = put(&mut g, Q, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(target));
        settle(&mut g);
    }
    assert_eq!(g.object_view(angel).damage, 4);
    assert_eq!(g.object_view(ally).damage, 2);
    assert_eq!(g.state.players[0].life, 16);
}

#[test]
fn storm_requires_the_same_name_and_a_second_real_payment() {
    let mut g = scenario(P);
    permanent(&mut g, "Harness the Storm");
    let wrong = put(&mut g, P, "Lightning Strike", Zone::Graveyard);
    let matching = put(&mut g, P, "Shock", Zone::Graveyard);
    let original = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    cast(&mut g, original, Some(Target::Player(Q)));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    targets(&mut g, &[Target::Card(matching)]);
    passes(&mut g);
    let object = g.object_ref(matching);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    targets(&mut g, &[Target::Player(Q)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(g.object_view(matching).zone, Zone::Graveyard);
}

#[test]
fn vampiric_discard_activations_have_distinct_prices_durations_and_limits() {
    for (name, mana, after) in [
        ("Heir of Falkenrath", [0; 6], (3, 2)),
        ("Markov Dreadknight", [0, 0, 1, 0, 0, 2], (5, 5)),
        ("Ravenous Bloodseeker", [0; 6], (3, 1)),
    ] {
        let mut g = scenario(P);
        let creature = permanent(&mut g, name);
        reject(&mut g, activation(creature));
        let discard = put(&mut g, P, "Swamp", Zone::Hand);
        put(&mut g, P, "Island", Zone::Hand);
        g.state.players[0].mana = mana;
        act(&mut g, activation(creature));
        materials(&mut g, &[discard]);
        assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if name == "Heir of Falkenrath" {
            reject(&mut g, activation(creature));
        }
        settle(&mut g);
        assert_eq!(stats(&g, creature), after, "{name}");
        match name {
            "Heir of Falkenrath" => assert_eq!(g.object_view(creature).name(), "Heir to the Night"),
            "Markov Dreadknight" => assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 2),
            _ => assert!(g.legal_actions().contains(&activation(creature))),
        }
        assert_eq!(
            g.keywords(creature).contains(Keywords::FLYING),
            name != "Ravenous Bloodseeker"
        );
        g.finish_cleanup();
        g.prepare_triggers();
        assert_eq!(
            stats(&g, creature),
            if name == "Ravenous Bloodseeker" {
                (1, 3)
            } else {
                after
            }
        );
    }
}

#[test]
fn howlpack_wolf_needs_another_friendly_wolf_or_werewolf_to_block() {
    for (owner, ally, allowed) in [
        (P, "Snarling Wolf", true),
        (P, "Kessig Prowler", true),
        (P, "Bear Cub", false),
        (Q, "Snarling Wolf", false),
    ] {
        let mut g = scenario(Q);
        let blocker = permanent(&mut g, "Howlpack Wolf");
        let attacker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        put(&mut g, owner, ally, Zone::Battlefield);
        attackers(&mut g, &[attacker]);
        passes(&mut g);
        let block = Action::Block { blocker, attacker };
        if allowed {
            act(&mut g, block);
        } else {
            reject(&mut g, block);
        }
    }
}

#[test]
fn aristocrat_can_sacrifice_itself_to_strengthen_only_its_remaining_vampires() {
    let mut g = scenario(P);
    let noble = permanent(&mut g, "Indulgent Aristocrat");
    assert!(g.keywords(noble).contains(Keywords::LIFELINK));
    let ally = put(&mut g, P, "Vampire Noble", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Vampire Noble", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activation(noble));
    let mut survives = g.clone();
    materials(&mut survives, &[bear]);
    settle(&mut survives);
    assert_eq!(stats(&survives, noble), (2, 2));
    materials(&mut g, &[noble]);
    settle(&mut g);
    assert_eq!(g.object_view(noble).zone, Zone::Graveyard);
    for id in [ally, enemy, bear] {
        assert_eq!(
            g.counter_count(id, CounterKind::PlusOne),
            u64::from(id == ally)
        );
    }
}

#[test]
fn inner_struggle_uses_the_creature_as_the_lifelinking_damage_source() {
    let mut g = scenario(P);
    let vampire = put(&mut g, Q, "Vampire Nighthawk", Zone::Battlefield);
    play(&mut g, "Inner Struggle", Some(Target::Card(vampire)));
    settle(&mut g);
    assert_eq!(g.object_view(vampire).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 22);
}

#[test]
fn forgemaster_hits_the_exact_opposing_creature_before_combat_damage() {
    for back in [false, true] {
        for blocks in [false, true] {
            let active = if blocks { Q } else { P };
            let mut g = scenario(if back { active.other() } else { active });
            let source = permanent(&mut g, "Kessig Forgemaster");
            let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            if back {
                g.finish_cleanup();
                g.prepare_triggers();
                settle(&mut g);
            }
            let (attacker, blocker) = if blocks {
                (other, source)
            } else {
                (source, other)
            };
            attackers(&mut g, &[attacker]);
            passes(&mut g);
            act(&mut g, Action::Block { blocker, attacker });
            act(&mut g, Action::FinishBlockers);
            settle(&mut g);
            assert_eq!(g.object_view(other).damage, if back { 2 } else { 1 });
            assert_eq!(g.object_view(source).damage, 0);
        }
    }
}

#[test]
fn stranger_checks_delirium_on_activation_and_offers_destruction_on_transform() {
    let mut g = scenario(P);
    let stranger = permanent(&mut g, "Kindly Stranger");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activation(stranger));
    let fourth = delirium(&mut g);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    act(&mut g, activation(stranger));
    pay(&mut g);
    g.move_object(fourth, Zone::Exile);
    passes(&mut g);
    assert_eq!(g.object_view(stranger).name(), "Demon-Possessed Witch");
    assert_eq!(stats(&g, stranger), (4, 3));
    targets(&mut g, &[Target::Card(enemy)]);
    passes(&mut g);
    for accept in [false, true] {
        let mut b = g.clone();
        act(&mut b, Action::ChooseOptional { accept });
        settle(&mut b);
        assert_eq!(b.on_battlefield(enemy), !accept);
    }
}

#[test]
fn indignation_counts_creatures_that_actually_reach_the_graveyard() {
    for replace in [false, true] {
        let mut g = scenario(P);
        if replace {
            put(&mut g, Q, "Rest in Peace", Zone::Battlefield);
        }
        let top =
            ["Bear Cub", "Swamp", "Wicker Witch"].map(|name| put(&mut g, P, name, Zone::Library));
        let card = soi(&mut g, P, "Liliana's Indignation", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: 3 });
        targets(&mut g, &[Target::Player(Q)]);
        pay(&mut g);
        settle(&mut g);
        for id in top {
            assert_eq!(
                g.object_view(id).zone,
                if replace {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(g.state.players[1].life, if replace { 20 } else { 16 });
    }
}

#[test]
fn whispers_takes_untaps_and_buffs_a_creature_until_cleanup() {
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[target as usize].tapped = true;
    madness(
        &mut g,
        "Malevolent Whispers",
        [0, 0, 0, 1, 0, 3],
        &[Target::Card(target)],
    );
    assert_eq!(g.object_view(target).controller, P);
    assert!(!g.object_view(target).tapped);
    assert!(g.keywords(target).contains(Keywords::HASTE));
    assert_eq!(stats(&g, target), (4, 2));
    g.finish_cleanup();
    g.prepare_triggers();
    assert_eq!(g.object_view(target).controller, Q);
    assert!(!g.keywords(target).contains(Keywords::HASTE));
    assert_eq!(stats(&g, target), (2, 2));
}

#[test]
fn mindwrack_mills_four_and_tests_the_live_type_count_only_on_resolution() {
    let mut g = scenario(P);
    let top =
        ["Bear Cub", "Shock", "Swamp", "Wicker Witch"].map(|n| put(&mut g, P, n, Zone::Library));
    let demon = play(&mut g, "Mindwrack Demon", None);
    settle(&mut g);
    assert!(
        g.keywords(demon)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    for id in top {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[0].library.len(), 8);
    step(&mut g, Step::Upkeep);
    assert!(!g.state.stack.is_empty());
    let mut reduced = g.clone();
    reduced.move_object(top[3], Zone::Exile);
    settle(&mut reduced);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(reduced.state.players[0].life, 16);
}

#[test]
fn necropod_must_sacrifice_a_different_creature_or_land_on_attack_and_block() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let source = permanent(&mut g, "Morkrut Necropod");
        assert!(g.keywords(source).contains(Keywords::MENACE));
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let land = put(&mut g, P, "Swamp", Zone::Battlefield);
        let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        if active == P {
            attackers(&mut g, &[source]);
        } else {
            attackers(&mut g, &[foe]);
            passes(&mut g);
            act(
                &mut g,
                Action::Block {
                    attacker: foe,
                    blocker: source,
                },
            );
            act(&mut g, Action::FinishBlockers);
        }
        passes(&mut g);
        for invalid in [source, foe] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::Sacrifice { object });
        }
        let paid = if active == P { bear } else { land };
        let object = g.object_ref(paid);
        act(&mut g, Action::Sacrifice { object });
        assert_eq!(g.object_view(paid).zone, Zone::Graveyard);
        assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    }
}

#[test]
fn olivia_adds_vampire_permanently_but_both_haste_effects_expire() {
    let mut g = scenario(P);
    let lord = play(&mut g, "Olivia, Mobilized for War", None);
    settle(&mut g);
    assert!(g.keywords(lord).contains(Keywords::FLYING));
    let card = put(&mut g, P, "Mountain", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    passes(&mut g);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(!decline.has_subtype(bear, "Vampire"));
    assert_eq!(stats(&decline, bear), (2, 2));
    branch(&mut g, Action::Discard { card });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert!(g.has_subtype(bear, "Bear") && g.has_subtype(bear, "Vampire"));
    assert!(g.keywords(bear).contains(Keywords::HASTE));
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
    let bloodsworn = permanent(&mut g, "Olivia's Bloodsworn");
    assert!(
        g.keywords(bloodsworn)
            .contains(Keywords::FLYING.union(Keywords::CANT_BLOCK))
    );
    let enemy = put(&mut g, Q, "Vampire Noble", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    act(&mut g, activation(bloodsworn));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    targets(&mut g, &[Target::Card(enemy)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(enemy).contains(Keywords::HASTE));
    g.finish_cleanup();
    g.prepare_triggers();
    for id in [enemy, bear] {
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
    assert!(g.has_subtype(bear, "Bear") && g.has_subtype(bear, "Vampire"));
    assert_eq!(stats(&g, bear), (3, 3));
}

#[test]
fn rider_makes_its_controller_discard_once_and_has_skulk() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Swamp", Zone::Hand);
    let kept = put(&mut g, P, "Shock", Zone::Hand);
    let rider = play(&mut g, "Pale Rider of Trostad", None);
    passes(&mut g);
    passes(&mut g);
    reject(&mut g, Action::DeclineEffectPayment);
    act(&mut g, Action::Discard { card });
    settle(&mut g);
    assert!(g.keywords(rider).contains(Keywords::SKULK));
    assert_eq!(g.object_view(kept).zone, Zone::Hand);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn pick_the_brain_searches_each_zone_only_with_delirium_and_a_nonland_name() {
    let mut g = scenario(P);
    let fourth = delirium(&mut g);
    let card = put(&mut g, Q, "Shock", Zone::Hand);
    let land = put(&mut g, Q, "Swamp", Zone::Hand);
    let other = put(&mut g, Q, "Divination", Zone::Library);
    let copies = [Zone::Hand, Zone::Library, Zone::Graveyard].map(|z| put(&mut g, Q, "Shock", z));
    let spell = soi(&mut g, P, "Pick the Brain", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    for delirious in [false, true] {
        let mut b = g.clone();
        if !delirious {
            b.move_object(fourth, Zone::Exile);
        }
        passes(&mut b);
        let object = Some(b.object_ref(land));
        reject(&mut b, Action::ChooseHandCard { object });
        let object = Some(b.object_ref(card));
        act(&mut b, Action::ChooseHandCard { object });
        assert_eq!(b.object_view(card).zone, Zone::Exile);
        if delirious {
            assert!(b.observe(Q).effect_choice.is_none());
            let object = b.object_ref(other);
            reject(&mut b, Action::SelectResolutionExile { object });
            for id in copies {
                let object = b.object_ref(id);
                act(&mut b, Action::SelectResolutionExile { object });
            }
            act(&mut b, Action::FinishSearch);
        }
        settle(&mut b);
        for id in copies {
            assert_eq!(b.object_view(id).zone == Zone::Exile, delirious);
        }
        assert_eq!(b.object_view(other).zone, Zone::Library);
        assert_eq!(b.object_view(land).zone, Zone::Hand);
    }
}

#[test]
fn relentless_dead_excludes_every_component_of_its_merged_death() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Relentless Dead");
    let card = put(&mut g, P, "Chittering Harvester", Zone::Hand);
    act(
        &mut g,
        Action::AnnounceMutate {
            card,
            face: CastFace::Normal,
            cost: ManaCost {
                generic: 4,
                colored: [0, 0, 1, 0, 0, 0],
            },
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    targets(&mut g, &[Target::Card(source)]);
    pay(&mut g);
    passes(&mut g);
    branch(&mut g, Action::ChooseMutationPlacement { on_top: false });
    settle(&mut g);
    put(&mut g, P, "Maskwood Nexus", Zone::Battlefield);
    let other = put(&mut g, P, "Chittering Harvester", Zone::Graveyard);
    play(&mut g, "Murder", Some(Target::Card(source)));
    passes(&mut g);
    let first = g.object_ref(card);
    branch(&mut g, Action::ChooseMergeOrder { first });
    order(&mut g);
    for id in [source, card] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    order(&mut g);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 6];
    for _ in 0..2 {
        passes(&mut g);
        let black = [0, 0, 1, 0, 0, 0];
        let payment = if g
            .legal_actions()
            .contains(&Action::PayResolutionMana { payment: black })
        {
            black
        } else {
            [0, 0, 0, 0, 0, 6]
        };
        act(&mut g, Action::PayResolutionMana { payment });
    }
    assert!(g.on_battlefield(other));
    for id in [source, card] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn relentless_dead_excludes_only_the_graveyard_object_created_by_its_death() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Relentless Dead");
    let zombie = put(&mut g, P, "Walking Corpse", Zone::Graveyard);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    order(&mut g);
    targets(&mut g, &[Target::Card(zombie)]);
    order(&mut g);
    let trigger = g
        .state
        .stack
        .iter()
        .find(|s| !s.targets.is_empty())
        .unwrap()
        .id;
    let original = g.object_ref(source);
    for reentered in [false, true] {
        let mut b = g.clone();
        if reentered {
            b.move_object(source, Zone::Hand);
            b.move_object(source, Zone::Graveyard);
            assert_ne!(original, b.object_ref(source));
        }
        act(&mut b, Action::Pass);
        let bend = put(&mut b, Q, "Bolt Bend", Zone::Hand);
        cast(&mut b, bend, Some(Target::Stack(trigger)));
        passes(&mut b);
        let action = Action::SetStackTarget {
            index: 0,
            target: Target::Card(source),
        };
        if reentered {
            branch(&mut b, action);
            act(&mut b, Action::FinishStackTargets);
            passes(&mut b);
            act(
                &mut b,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 2],
                },
            );
            assert!(b.on_battlefield(source));
        } else {
            reject(&mut b, action);
        }
    }
}

#[test]
fn relentless_dead_fixes_x_before_redirecting_or_copying_the_trigger() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Relentless Dead");
    let engine = put(&mut g, P, "Lithoform Engine", Zone::Battlefield);
    let first = put(&mut g, P, "Walking Corpse", Zone::Graveyard);
    let second = put(&mut g, P, "Walking Corpse", Zone::Graveyard);
    let cheaper = put(&mut g, P, "Diregraf Ghoul", Zone::Graveyard);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    order(&mut g);
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    order(&mut g);
    let trigger = g
        .state
        .stack
        .iter()
        .find(|s| !s.targets.is_empty())
        .unwrap()
        .id;
    for copy in [false, true] {
        let mut b = g.clone();
        if copy {
            act(&mut b, activation(engine));
            targets(&mut b, &[Target::Stack(trigger)]);
            pay(&mut b);
        } else {
            act(&mut b, Action::Pass);
            let bend = put(&mut b, Q, "Bolt Bend", Zone::Hand);
            cast(&mut b, bend, Some(Target::Stack(trigger)));
        }
        passes(&mut b);
        let change = |id| Action::SetStackTarget {
            index: 0,
            target: Target::Card(id),
        };
        reject(&mut b, change(cheaper));
        branch(&mut b, change(second));
        act(&mut b, Action::FinishStackTargets);
        assert_eq!(b.state.stack.last().unwrap().x, Some(2));
        passes(&mut b);
        reject(
            &mut b,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        branch(
            &mut b,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        assert!(b.on_battlefield(second));
        assert_eq!(b.object_view(first).zone, Zone::Graveyard);
        assert_eq!(b.object_view(cheaper).zone, Zone::Graveyard);
    }
}

#[test]
fn relentless_dead_pays_independent_prices_to_return_itself_and_a_different_zombie() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Relentless Dead");
    assert!(g.keywords(source).contains(Keywords::MENACE));
    let zombie = put(&mut g, P, "Walking Corpse", Zone::Graveyard);
    let ago = put(&mut g, Q, "Walking Corpse", Zone::Graveyard);
    let wrong = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    order(&mut g);
    for id in [source, ago, wrong] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    targets(&mut g, &[Target::Card(zombie)]);
    order(&mut g);
    for accept in [false, true] {
        let mut b = g.clone();
        for _ in 0..2 {
            passes(&mut b);
            if !accept {
                act(&mut b, Action::DeclineResolutionMana);
                continue;
            }
            let black = [0, 0, 1, 0, 0, 0];
            let payment = if b
                .legal_actions()
                .contains(&Action::PayResolutionMana { payment: black })
            {
                black
            } else {
                [0, 0, 0, 0, 0, 2]
            };
            reject(
                &mut b,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 1],
                },
            );
            act(&mut b, Action::PayResolutionMana { payment });
        }
        assert_eq!(
            b.object_view(source).zone,
            if accept { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(
            b.object_view(zombie).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if accept {
            assert_eq!(b.state.players[0].mana, [0; 6]);
        }
    }
}

#[test]
fn scourge_wolf_gains_and_loses_double_strike_as_card_types_change() {
    let mut g = scenario(P);
    let wolf = permanent(&mut g, "Scourge Wolf");
    assert!(g.keywords(wolf).contains(Keywords::FIRST_STRIKE));
    assert!(!g.keywords(wolf).contains(Keywords::DOUBLE_STRIKE));
    let fourth = delirium(&mut g);
    assert!(
        g.keywords(wolf)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE))
    );
    g.move_object(fourth, Zone::Exile);
    assert!(!g.keywords(wolf).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn prodder_reveals_on_its_controllers_upkeep_and_opponent_decides_the_outcome() {
    let mut g = scenario(P);
    let prodder = permanent(&mut g, "Sin Prodder");
    assert!(g.keywords(prodder).contains(Keywords::MENACE));
    let card = put(&mut g, P, "Hill Giant", Zone::Library);
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for viewer in [P, Q] {
        assert_eq!(
            g.observe(viewer).known_library_top[0].unwrap().card,
            Card::HillGiant
        );
    }
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(card).zone, Zone::Hand);
    assert!(
        decline
            .observe(Q)
            .known_hand
            .contains(&decline.object_ref(card))
    );
    assert_eq!(decline.state.players[1].life, 20);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn concoction_pays_all_five_costs_before_the_target_can_be_saved() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Sinister Concoction");
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let top = put(&mut g, P, "Bear Cub", Zone::Library);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 0];
    reject(&mut g, activation(source));
    let discard = put(&mut g, P, "Shock", Zone::Hand);
    act(&mut g, activation(source));
    targets(&mut g, &[Target::Card(victim)]);
    act(&mut g, Action::BeginOrderedCosts);
    assert_eq!(g.observe(P).cast_costs.unwrap().clauses.len(), 5);
    materials(&mut g, &[discard]);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    for id in [top, discard, source] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
    let mut escaped = g.clone();
    escaped.move_object(victim, Zone::Hand);
    settle(&mut escaped);
    assert_eq!(escaped.object_view(victim).zone, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn skin_invasion_requires_its_host_to_attack_then_returns_under_aura_control() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Skin Invasion", Some(Target::Card(host)));
    settle(&mut g);
    let first = g.object_ref(aura);
    let mut stolen = g.clone();
    stolen.record_control(first, Q, None);
    stolen.record_control(stolen.object_ref(host), P, None);
    stolen.move_object(host, Zone::Graveyard);
    stolen.state_based_actions();
    stolen.prepare_triggers();
    settle(&mut stolen);
    assert_eq!(stolen.object_view(aura).name(), "Skin Shedder");
    assert_eq!(stolen.object_view(aura).controller, Q);

    let mut replaced = g.clone();
    put(&mut replaced, Q, "Rest in Peace", Zone::Battlefield);
    replaced.move_object(host, Zone::Graveyard);
    replaced.state_based_actions();
    replaced.prepare_triggers();
    settle(&mut replaced);
    assert_eq!(replaced.object_view(host).zone, Zone::Exile);
    assert_eq!(replaced.object_view(aura).zone, Zone::Exile);
    g.finish_cleanup();
    g.prepare_triggers();
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: host });
    act(&mut g, Action::FinishAttackers);
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    let mut blinked = g.clone();
    blinked.move_object(aura, Zone::Hand);
    blinked.move_object(aura, Zone::Graveyard);
    settle(&mut blinked);
    assert_eq!(blinked.object_view(aura).zone, Zone::Graveyard);
    settle(&mut g);
    assert_ne!(g.object_ref(aura), first);
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(g.object_view(aura).controller, P);
    assert_eq!(g.object_view(aura).name(), "Skin Shedder");
    assert_eq!(stats(&g, aura), (3, 4));
}

#[test]
fn motives_can_be_flashed_in_on_the_other_players_turn() {
    let mut g = scenario(Q);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    let aura = play(&mut g, "Spiteful Motives", Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (5, 2));
    assert!(g.keywords(bear).contains(Keywords::FIRST_STRIKE));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(!g.keywords(bear).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn masquerade_and_youths_use_madness_and_only_the_attacking_vampire_gets_a_counter() {
    let mut g = scenario(P);
    let mana = [0, 0, 0, 1, 0, 2];
    madness(&mut g, "Stensia Masquerade", mana, &[]);
    let youth = madness(&mut g, "Incorrigible Youths", mana, &[]);
    assert!(g.keywords(youth).contains(Keywords::HASTE));
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Vampire Noble", Zone::Battlefield);
    attackers(&mut g, &[bear, youth]);
    for id in [bear, youth, idle] {
        assert_eq!(g.keywords(id).contains(Keywords::FIRST_STRIKE), id != idle);
    }
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[1].life, 14);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(stats(&g, youth), (5, 4));
    for id in [bear, idle] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    }
}

#[test]
fn slaughter_rechecks_delirium_and_requires_distinct_sacrifice_types() {
    for victim in [P, Q] {
        let mut g = scenario(P);
        let fourth = delirium(&mut g);
        let walker = put(&mut g, victim, "Liliana of the Veil", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 3));
        let first = put(&mut g, victim, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, victim, "Hill Giant", Zone::Battlefield);
        play(&mut g, "To the Slaughter", Some(Target::Player(victim)));
        let mut one = g.clone();
        one.move_object(fourth, Zone::Exile);
        passes(&mut one);
        assert_eq!(one.actor(), Some(victim));
        let object = one.object_ref(walker);
        act(&mut one, Action::Sacrifice { object });
        settle(&mut one);
        assert_eq!(one.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(one.object_view(first).zone, Zone::Battlefield);
        passes(&mut g);
        let object = g.object_ref(first);
        act(&mut g, Action::Sacrifice { object });
        assert_eq!(g.object_view(first).zone, Zone::Battlefield);
        let object = g.object_ref(second);
        reject(&mut g, Action::Sacrifice { object });
        let object = g.object_ref(walker);
        act(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(g.object_view(first).zone, Zone::Graveyard);
        assert_eq!(g.object_view(second).zone, Zone::Battlefield);
    }

    // One mixed permanent can fill either slot but cannot be paid twice.
    let mut g = scenario(P);
    delirium(&mut g);
    let mixed = put(&mut g, P, "Gideon Blackblade", Zone::Battlefield);
    g.set_counters(mixed, Counters::of(CounterKind::Loyalty, 4));
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    play(&mut g, "To the Slaughter", Some(Target::Player(P)));
    passes(&mut g);
    let object = g.object_ref(mixed);
    act(&mut g, Action::Sacrifice { object });
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(bear);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    for id in [mixed, bear] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn triskaidekaphobia_checks_both_players_on_resolution_before_the_life_change() {
    let mut g = scenario(P);
    permanent(&mut g, "Triskaidekaphobia");
    step(&mut g, Step::Upkeep);
    for mode in [0, 1] {
        let mut b = g.clone();
        branch(&mut b, Action::ChooseMode { mode });
        for (own, other, outcome) in [
            (13, 13, Some(Outcome::Draw)),
            (12, 13, Some(Outcome::Winner(P))),
            (13, 14, Some(Outcome::Winner(Q))),
            (12, 14, None),
        ] {
            let mut r = b.clone();
            r.state.players[0].life = own;
            r.state.players[1].life = other;
            settle(&mut r);
            assert_eq!(r.outcome(), outcome);
            if outcome.is_none() {
                let delta = if mode == 0 { 1 } else { -1 };
                assert_eq!(r.state.players[0].life, own + delta);
                assert_eq!(r.state.players[1].life, other + delta);
            }
        }
    }
}

#[test]
fn kindred_protects_either_attacking_type_including_an_opponents_attacker() {
    for attacker in ["Snarling Wolf", "Kessig Prowler"] {
        let mut g = scenario(Q);
        let kindred = permanent(&mut g, "Ulrich's Kindred");
        assert!(g.keywords(kindred).contains(Keywords::TRAMPLE));
        let beast = put(&mut g, Q, attacker, Zone::Battlefield);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        attackers(&mut g, &[beast, bear]);
        act(&mut g, Action::Pass);
        g.state.players[0].mana = [0, 0, 0, 0, 1, 3];
        act(&mut g, activation(kindred));
        for id in [kindred, bear] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        targets(&mut g, &[Target::Card(beast)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert!(g.keywords(beast).contains(Keywords::INDESTRUCTIBLE));
        g.finish_cleanup();
        g.prepare_triggers();
        assert!(!g.keywords(beast).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn wolf_of_devils_breach_cannot_hit_players_and_uses_the_actual_discarded_mana_value() {
    let mut g = scenario(P);
    let wolf = permanent(&mut g, "Wolf of Devil's Breach");
    let victim = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 3));
    let discarded = put(&mut g, P, "Fiery Temper", Zone::Hand);
    put(&mut g, P, "Forest", Zone::Hand);
    attackers(&mut g, &[wolf]);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(walker)
    }));
    targets(&mut g, &[Target::Card(victim)]);
    let payment = [0, 0, 0, 1, 0, 1];
    g.state.players[0].mana = payment;
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.object_view(discarded).zone, Zone::Hand);
    let object = g.object_ref(discarded);
    act(&mut g, Action::ChooseAdditionalCost { object });
    assert!(
        g.observe(Q)
            .resolution_payment
            .unwrap()
            .selected_objects
            .is_empty()
    );
    branch(&mut g, Action::PayResolutionMana { payment });
    assert_eq!(g.object_view(discarded).zone, Zone::Exile);
    assert_eq!(g.object_view(victim).damage, 3);
    assert_eq!(g.state.stack.len(), 1);
}
