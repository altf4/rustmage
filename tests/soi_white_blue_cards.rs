//! Played Shadows over Innistrad white and blue card scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn named(g: &mut Game, p: Player, name: &str, zone: Zone) -> CardId {
    spawn(
        g,
        p,
        Card::from_name(name).unwrap_or_else(|| panic!("missing {name}")),
        zone,
    )
}

fn board(g: &mut Game, name: &str) -> CardId {
    named(g, P, name, Zone::Battlefield)
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn priority(g: &mut Game, p: Player) {
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(p));
}

fn step(g: &mut Game, s: Step) {
    g.begin_step(s);
    g.prepare_triggers();
}

fn play(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let spell = named(g, P, name, Zone::Hand);
    cast(g, spell, target.map(Target::Card));
    settle(g);
    spell
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn aim(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_needed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn materials(g: &mut Game, materials: &[CardId]) {
    let mut i = 0;
    for _ in 0..20 {
        if g.state.announcing.is_none() {
            assert_eq!(i, materials.len());
            return;
        }
        if matches!(g.state.pending, Pending::AdditionalCost { .. }) {
            let object = g.object_ref(materials[i]);
            act(g, Action::ChooseAdditionalCost { object });
            i += 1;
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::FinishTargets
                )
            });
        }
    }
    panic!("unresolved cost {:?}", g.state.pending);
}

fn delirium(g: &mut Game, p: Player) {
    for name in ["Forest", "Wind Drake", "Divination", "Shock"] {
        put(g, p, name, Zone::Graveyard);
    }
}

fn hit_player(g: &mut Game, attacker: CardId) {
    step(g, Step::BeginCombat);
    settle(g);
    passes(g);
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    settle(g);
    passes(g);
    act(g, Action::FinishBlockers);
    passes(g);
}

fn tokens(g: &Game, p: Player, id: u16) -> Vec<CardId> {
    g.controlled_token_ids(p)
        .filter(|&card| g.object_view(card).card == Card::from_catalogue_id(id))
        .collect()
}

fn clues(g: &Game, p: Player) -> Vec<CardId> {
    tokens(g, p, 5296)
}

fn branch(g: &mut Game, action: Action) {
    let p = g.actor().unwrap();
    let start = g.snapshot();
    let i = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut other = scenario(p.other());
    other.restore(&start).unwrap();
    other.apply_index(p, other.revision(), i).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), other.snapshot());
    other.restore(&start).unwrap();
    assert_eq!(other.snapshot(), start);
}

#[test]
fn jace_emblem_counters_only_the_opponents_first_spell_each_turn() {
    let mut g = scenario(P);
    g.create_emblem(P, Card::from_catalogue_id(18186));
    let own = play(&mut g, "Bear Cub", None);
    assert!(g.on_battlefield(own));
    for life in [20, 18] {
        priority(&mut g, Q);
        let spell = put(&mut g, Q, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(P)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].life, life);
    }
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    g.state.players[1].mana = [8; 6];
    let other = put(&mut g, Q, "Bear Cub", Zone::Hand);
    cast(&mut g, other, None);
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn researcher_checks_the_card_actually_milled_and_keeps_flying() {
    for (name, flip, destination) in [
        ("Shock", true, Zone::Graveyard),
        ("Divination", true, Zone::Graveyard),
        ("Shock", true, Zone::Exile),
        ("Grizzly Bears", false, Zone::Graveyard),
    ] {
        let mut g = scenario(P);
        let unit = board(&mut g, "Aberrant Researcher");
        let original = g.object_ref(unit);
        if destination == Zone::Exile {
            put(&mut g, Q, "Leyline of the Void", Zone::Battlefield);
        }
        let top = put(&mut g, P, name, Zone::Library);
        assert!(g.keywords(unit).contains(Keywords::FLYING));
        assert_eq!(stats(&g, unit), (3, 2));
        step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, destination);
        assert_eq!(g.object_ref(unit), original);
        assert_eq!(g.object_view(unit).name() == "Perfected Form", flip);
        assert_eq!(stats(&g, unit), if flip { (5, 4) } else { (3, 2) });
        assert!(g.keywords(unit).contains(Keywords::FLYING));
    }
}

#[test]
fn watching_grants_only_current_nontoken_allies_vigilance_and_a_bonus() {
    let mut g = scenario(P);
    let own = board(&mut g, "Bear Cub");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let token = spawn(&mut g, P, Card::from_catalogue_id(5342), Zone::Battlefield);
    let anthem = play(&mut g, "Always Watching", None);
    let late = board(&mut g, "Grizzly Bears");
    for id in [own, late, enemy, token] {
        let eligible = id == own || id == late;
        assert_eq!(g.keywords(id).contains(Keywords::VIGILANCE), eligible);
        assert_eq!(
            stats(&g, id),
            if eligible {
                (3, 3)
            } else if id == token {
                (1, 1)
            } else {
                (2, 2)
            }
        );
    }
    g.change_controller(g.object_ref(anthem), Q);
    assert_eq!(stats(&g, own), (2, 2));
    assert!(!g.keywords(late).contains(Keywords::VIGILANCE));
    assert!(g.keywords(enemy).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, enemy), (3, 3));

    for n in [40, 171] {
        let mut game = scenario(P);
        board(&mut game, "Always Watching");
        let army: Vec<_> = (0..n).map(|_| board(&mut game, "Bear Cub")).collect();
        let token = spawn(
            &mut game,
            P,
            Card::from_catalogue_id(5342),
            Zone::Battlefield,
        );
        for attacking in [false, true] {
            if attacking {
                game.state
                    .attackers
                    .extend(army.iter().map(|&card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    }));
                game.state.step = Step::Blockers;
            }
            let budget = 200 * game.state.objects.len();
            Game::limit_next_legality_check(budget);
            let abilities = game
                .check_work(|| ability_evaluation::evaluate_abilities(&game))
                .expect("bounded vigilance grant");
            Game::limit_next_legality_check(budget);
            game.check_work(|| {
                let query = game.characteristic_query();
                for &id in &army {
                    assert_eq!(
                        abilities.result.objects[id as usize].keywords,
                        Keywords::VIGILANCE
                    );
                    assert_eq!(query.keywords(id), Keywords::VIGILANCE);
                    let stats = query.stats(id);
                    assert_eq!((stats.power, stats.toughness), (3, 3));
                }
                assert!(!query.keywords(token).contains(Keywords::VIGILANCE));
                assert_eq!(query.stats(token).power, 1);
            })
            .expect("bounded anthem query");
        }
    }
}

#[test]
fn deliverance_checks_delirium_at_damage_and_again_at_resolution() {
    let mut g = scenario(P);
    let angel = board(&mut g, "Angel of Deliverance");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    delirium(&mut g, Q);
    let mut below = g.clone();
    hit_player(&mut below, angel);
    assert!(below.state.stack.is_empty());
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    for n in ["Wind Drake", "Shock", "Divination"] {
        put(&mut g, P, n, Zone::Graveyard);
    }
    hit_player(&mut g, angel);
    reject(&mut g, target(angel));
    aim(&mut g, Target::Card(enemy));
    let mut reduced = g.clone();
    reduced.move_object(land, Zone::Exile);
    settle(&mut reduced);
    assert!(reduced.on_battlefield(enemy));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
}

#[test]
fn avacyn_protects_on_entry_then_purifies_only_after_a_nonangel_dies() {
    let mut g = scenario(Q);
    let ally = board(&mut g, "Hill Giant");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    priority(&mut g, P);
    let avacyn = play(&mut g, "Archangel Avacyn", None);
    assert!(
        g.keywords(avacyn)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    for id in [avacyn, ally] {
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    assert!(!g.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    g.state.players[0].mana = [8; 6];
    assert!(!g.keywords(ally).contains(Keywords::INDESTRUCTIBLE));
    let angel = board(&mut g, "Serra Angel");
    play(&mut g, "Murder", Some(angel));
    assert!(g.observe(P).delayed_steps.is_none());
    let victim = board(&mut g, "Bear Cub");
    play(&mut g, "Murder", Some(victim));
    assert_eq!(g.observe(P).delayed_steps.as_ref().unwrap().len(), 1);
    assert_eq!(stats(&g, avacyn), (4, 4));
    let original = g.object_ref(avacyn);
    g.finish_cleanup();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.active, Q);
    assert_eq!(g.object_ref(avacyn), original);
    assert_eq!(g.object_view(avacyn).name(), "Avacyn, the Purifier");
    assert_eq!(stats(&g, avacyn), (6, 5));
    assert!(g.keywords(avacyn).contains(Keywords::FLYING));
    assert_eq!(g.object_view(avacyn).damage, 0);
    assert_eq!(g.object_view(avacyn).colors, colors::RED);
    for id in [ally, enemy] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn missionaries_recheck_equipment_and_only_exile_until_they_leave() {
    let mut g = scenario(P);
    let unit = board(&mut g, "Avacynian Missionaries");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let sword = board(&mut g, "Short Sword");
    assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(unit)));
    step(&mut g, Step::End);
    let mut detached = g.clone();
    detached.move_object(sword, Zone::Graveyard);
    settle(&mut detached);
    assert_eq!(stats(&detached, unit), (3, 3));
    passes(&mut g);
    assert_eq!(g.object_view(unit).name(), "Lunarch Inquisitors");
    reject(&mut g, target(unit));
    aim(&mut g, Target::Card(enemy));
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.on_battlefield(enemy));
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    play(&mut g, "Unsummon", Some(unit));
    assert!(g.on_battlefield(enemy));
    assert_eq!(g.object_view(unit).zone, Zone::Hand);
}

#[test]
fn moonsilver_binds_attacks_blocks_and_transformation_then_moves_once() {
    let mut g = scenario(P);
    let first = board(&mut g, "Kessig Prowler");
    let second = board(&mut g, "Bear Cub");
    let cost = board(&mut g, "Forest");
    let aura = play(&mut g, "Bound by Moonsilver", Some(first));
    act(&mut g, activation(first, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, first), (2, 1));
    act(&mut g, activation(aura, 0));
    aim(&mut g, Target::Card(second));
    let object = g.object_ref(aura);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    materials(&mut g, &[cost]);
    assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(second, Zone::Exile);
    settle(&mut stale);
    assert_eq!(
        stale.object_view(aura).attached_to,
        Some(stale.object_ref(first))
    );
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(second)));
    reject(&mut g, activation(aura, 0));
    act(&mut g, activation(first, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(first).name(), "Sinuous Predator");
    let mut other = g.clone();
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    reject(&mut g, Action::Attack { card: second });
    other.finish_cleanup();
    let attacker = put(&mut other, Q, "Bear Cub", Zone::Battlefield);
    step(&mut other, Step::BeginCombat);
    reject(&mut other, activation(aura, 0));
    passes(&mut other);
    act(&mut other, Action::Attack { card: attacker });
    act(&mut other, Action::FinishAttackers);
    passes(&mut other);
    reject(
        &mut other,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
}

#[test]
fn concentration_and_suspicions_counter_spells_but_only_suspicions_investigates_three_times() {
    for (name, expected, madness) in [
        ("Broken Concentration", 0, false),
        ("Broken Concentration", 0, true),
        ("Confirm Suspicions", 3, false),
    ] {
        let mut g = scenario(Q);
        let threat = put(&mut g, Q, "Hill Giant", Zone::Hand);
        cast(&mut g, threat, None);
        priority(&mut g, P);
        let answer = named(&mut g, P, name, Zone::Hand);
        if madness {
            let outlet = board(&mut g, "Olivia's Dragoon");
            act(&mut g, activation(outlet, 0));
            materials(&mut g, &[answer]);
            assert_eq!(g.object_view(answer).zone, Zone::Exile);
            passes(&mut g);
            let object = g.object_ref(answer);
            act(
                &mut g,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            aim(&mut g, Target::Spell(threat));
            act(
                &mut g,
                Action::PayCosts {
                    payment: [0, 1, 0, 0, 0, 3],
                },
            );
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            assert_eq!(
                g.state.stack.last().unwrap().cast.unwrap().method,
                CastMethod::Madness
            );
        } else {
            cast(&mut g, answer, Some(Target::Spell(threat)));
        }
        let mut unc = g.clone();
        let id = unc.state.stack[0].id;
        unc.mark_spell_uncounterable(id);
        settle(&mut unc);
        assert!(unc.on_battlefield(threat));
        assert_eq!(clues(&unc, P).len(), expected);
        settle(&mut g);
        assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
        assert_eq!(g.object_view(answer).zone, Zone::Graveyard);
        assert_eq!(clues(&g, P).len(), expected);
        assert_eq!(g.state.players[0].turn_facts.investigated, expected > 0);
    }
}

#[test]
fn bishop_checks_the_cast_mana_value_before_the_creature_enters() {
    let mut g = scenario(P);
    let bishop = play(&mut g, "Bygone Bishop", None);
    assert!(g.keywords(bishop).contains(Keywords::FLYING));
    for (name, total) in [
        ("Hill Giant", 0),
        ("Wind Drake", 1),
        ("Short Sword", 1),
        ("Bear Cub", 2),
    ] {
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, None);
        if g.state.stack.len() > 1 {
            passes(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Stack);
        }
        assert_eq!(clues(&g, P).len(), total);
        settle(&mut g);
    }
    for (value, total) in [(4, 2), (3, 3)] {
        let card = put(&mut g, P, "Stonecoil Serpent", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(clues(&g, P).len(), total);
    }
}

#[test]
fn deterrence_makes_the_owner_discard_only_if_a_zombie_remains() {
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Shambling Ghast", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let held = put(&mut g, Q, "Forest", Zone::Hand);
    let land = board(&mut g, "Island");
    let spell = named(&mut g, P, "Compelling Deterrence", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(land));
    aim(&mut g, Target::Card(stolen));
    pay(&mut g);
    let mut alone = g.clone();
    settle(&mut alone);
    assert_eq!(alone.object_view(stolen).zone, Zone::Hand);
    assert_eq!(alone.object_view(held).zone, Zone::Hand);
    board(&mut g, "Festering Mummy");
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert!(
        g.legal_actions()
            .contains(&Action::Discard { card: stolen })
    );
    assert!(!g.observe(P).objects.iter().any(|row| row.id == held));
    branch(&mut g, Action::Discard { card: held });
    assert_eq!(g.object_view(held).zone, Zone::Graveyard);
}

#[test]
fn sleuth_transforms_on_sacrifice_then_prowess_and_player_damage_apply() {
    let mut g = scenario(P);
    let source = board(&mut g, "Daring Sleuth");
    let mut other = g.clone();
    let intruder = board(&mut other, "Ravenous Intruder");
    let stolen = put(&mut other, Q, "Candlestick", Zone::Battlefield);
    other.change_controller(other.object_ref(stolen), P);
    act(&mut other, activation(intruder, 0));
    materials(&mut other, &[stolen]);
    passes(&mut other);
    assert_eq!(other.object_view(stolen).zone, Zone::Graveyard);
    assert_eq!(stats(&other, source), (3, 2));
    assert_eq!(stats(&other, intruder), (1, 2));
    settle(&mut other);
    assert_eq!(stats(&other, intruder), (3, 4));

    let clue = spawn(&mut g, P, Card::from_catalogue_id(5296), Zone::Battlefield);
    act(&mut g, activation(clue, 0));
    pay(&mut g);
    passes(&mut g);
    assert_eq!(
        g.object_view(source).name(),
        "Bearer of Overwhelming Truths"
    );
    assert_eq!(stats(&g, source), (3, 2));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    play(&mut g, "Short Sword", None);
    assert_eq!(stats(&g, source), (4, 3));
    hit_player(&mut g, source);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(clues(&g, P).len(), 1);
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (3, 2));
}

#[test]
fn declaration_counts_nontoken_namesakes_even_with_a_token_target() {
    let mut g = scenario(P);
    let own = board(&mut g, "Grizzly Bears");
    let other = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let token = g.state.objects.len() as CardId;
    g.stage_copy_creation(Q, CopyRecipe::new(Card::GrizzlyBears), 1);
    assert!(!g.advance_replacements(false));
    assert!(!g.advance_entries());
    assert!(g.object_view(token).is_token());
    play(&mut g, "Declaration in Stone", Some(token));
    assert_eq!(g.object_view(other).zone, Zone::Exile);
    assert!(!g.on_battlefield(token));
    assert!(g.on_battlefield(own));
    assert_eq!(clues(&g, Q).len(), 1);
    assert!(clues(&g, P).is_empty());
}

#[test]
fn descend_exiles_both_teams_before_the_delirium_angel_arrives() {
    for met in [false, true] {
        let mut g = scenario(P);
        let bodies = [P, Q].map(|p| put(&mut g, p, "Bear Cub", Zone::Battlefield));
        let land = board(&mut g, "Island");
        delirium(&mut g, Q);
        for name in ["Forest", "Wind Drake", "Shock"] {
            put(&mut g, P, name, Zone::Graveyard);
        }
        if met {
            put(&mut g, P, "Divination", Zone::Graveyard);
        }
        play(&mut g, "Descend upon the Sinful", None);
        for id in bodies {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert!(g.on_battlefield(land));
        let angels = tokens(&g, P, 9835);
        assert_eq!(angels.len(), usize::from(met));
        if met {
            let id = angels[0];
            assert_eq!(stats(&g, id), (4, 4));
            assert!(g.keywords(id).contains(Keywords::FLYING));
            assert_eq!(g.object_view(id).colors, colors::WHITE);
        }
    }
}

#[test]
fn cavalry_and_trawler_create_different_tokens_and_count_only_friendly_spirits() {
    let mut g = scenario(P);
    let cavalry = play(&mut g, "Drogskol Cavalry", None);
    assert!(g.keywords(cavalry).contains(Keywords::FLYING));
    assert_eq!(g.state.players[0].life, 20);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    act(&mut g, activation(cavalry, 0));
    pay(&mut g);
    settle(&mut g);
    let spirit = tokens(&g, P, 5342)[0];
    assert_eq!(stats(&g, spirit), (1, 1));
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
    assert_eq!(g.state.players[0].life, 22);
    g.state.players[0].mana = [8; 6];
    let trawler = play(&mut g, "Drunau Corpse Trawler", None);
    assert_eq!(g.state.players[0].life, 22);
    let zombie = tokens(&g, P, 5258)[0];
    assert_eq!(stats(&g, zombie), (2, 2));
    assert_eq!(g.object_view(zombie).colors, colors::BLACK);
    g.change_controller(g.object_ref(zombie), Q);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    act(&mut g, activation(trawler, 0));
    reject(&mut g, target(spirit));
    aim(&mut g, Target::Card(zombie));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(zombie).contains(Keywords::DEATHTOUCH));
    g.finish_cleanup();
    assert!(!g.keywords(zombie).contains(Keywords::DEATHTOUCH));
}

#[test]
fn interlude_blinks_the_remaining_controlled_targets_until_end_step() {
    let mut g = scenario(P);
    let own = board(&mut g, "Bear Cub");
    let stolen = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let spell = named(&mut g, P, "Eerie Interlude", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(enemy));
    let mut empty = g.clone();
    act(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert!(empty.on_battlefield(own));
    for id in [own, stolen] {
        act(&mut g, target(id));
    }
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    let mut partial = g.clone();
    partial.move_object(own, Zone::Hand);
    settle(&mut partial);
    assert_eq!(partial.object_view(stolen).zone, Zone::Exile);
    settle(&mut g);
    for id in [own, stolen] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    step(&mut g, Step::End);
    settle(&mut g);
    assert!(g.on_battlefield(own) && g.on_battlefield(stolen));
    assert_eq!(g.object_view(stolen).controller, Q);
}

#[test]
fn engulf_counts_controlled_islands_and_uses_live_toughness_for_both_players() {
    let mut g = scenario(P);
    board(&mut g, "Island");
    let dual = board(&mut g, "Breeding Pool");
    put(&mut g, Q, "Island", Zone::Battlefield);
    let small = board(&mut g, "Bear Cub");
    let equal = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let high = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.objects[equal as usize].gained_keywords = Keywords::HEXPROOF;
    let spell = named(&mut g, P, "Engulf the Shore", Zone::Hand);
    cast(&mut g, spell, None);
    let mut fewer = g.clone();
    fewer.move_object(dual, Zone::Hand);
    settle(&mut fewer);
    assert!(fewer.on_battlefield(small));
    assert!(fewer.on_battlefield(equal));
    let mut larger = g.clone();
    let growth = put(&mut larger, P, "Giant Growth", Zone::Hand);
    cast(&mut larger, growth, Some(Target::Card(small)));
    settle(&mut larger);
    assert!(larger.on_battlefield(small));
    settle(&mut g);
    assert!(g.on_battlefield(high));
    for id in [small, equal] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn mass_return_uses_chosen_x_for_every_nonland_without_targeting() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ReturnNonlandsAtMostManaValue(
                AmountValue::ChosenX,
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Entrancing Melody").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RETURN)]);
    for value in [0, 2] {
        let mut game = scenario(P);
        let zero = put(&mut game, P, "Ornithopter", Zone::Battlefield);
        let two = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let above = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, Q, "Scene of the Crime", Zone::Battlefield);
        let token = spawn(&mut game, Q, Card(5266), Zone::Battlefield);
        game.state.objects[token as usize].copy_kind = CopyKind::Token;
        game.state.objects[two as usize].controller = P;
        game.state.objects[two as usize].gained_keywords = Keywords::HEXPROOF;

        let spell = spawn(&mut game, P, definition, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        settle(&mut game);

        assert_eq!(game.object_view(zero).zone, Zone::Hand);
        assert_eq!(game.object_view(two).zone == Zone::Hand, value == 2);
        assert_eq!(game.object_view(two).owner, Q);
        assert!(!game.on_battlefield(token));
        assert!(game.on_battlefield(above) && game.on_battlefield(land));
    }
}

#[test]
fn epiphany_reveals_x_plus_one_and_hands_the_choice_to_the_opponent() {
    let mut g = scenario(P);
    let ids = ["Bear Cub", "Shock", "Divination"].map(|name| put(&mut g, P, name, Zone::Library));
    let card = named(&mut g, P, "Epiphany at the Drownyard", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    passes(&mut g);
    for p in [P, Q] {
        assert_eq!(g.observe(p).zone_reveals.len(), 3);
    }
    for id in ids.into_iter().rev() {
        let object = g.object_ref(id);
        let pile = if id == ids[1] {
            LibraryPile::First
        } else {
            LibraryPile::Second
        };
        act(&mut g, Action::AssignLibraryPile { object, pile });
    }
    assert_eq!(g.actor(), Some(Q));
    branch(
        &mut g,
        Action::ChooseLibraryPile {
            pile: LibraryPile::First,
        },
    );
    for id in ids {
        assert_eq!(
            g.object_view(id).zone,
            if id == ids[1] {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
    }
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(ids[1])));
}

#[test]
fn first_investigation_adds_one_clue_and_fleeting_memories_mills_for_a_real_sacrifice() {
    let mut g = scenario(P);
    let observer = play(&mut g, "Erdwal Illuminator", None);
    assert!(g.keywords(observer).contains(Keywords::FLYING));
    play(&mut g, "Fleeting Memories", None);
    assert_eq!(clues(&g, P).len(), 2);
    play(&mut g, "Thraben Inspector", None);
    assert_eq!(clues(&g, P).len(), 3);
    let clue = clues(&g, P)[0];
    act(&mut g, activation(clue, 0));
    pay(&mut g);
    aim(&mut g, Target::Player(Q));
    passes(&mut g);
    assert_eq!(g.state.players[1].library.len(), 5);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn creation_offers_a_whole_hand_exchange_at_upkeep() {
    let mut g = scenario(P);
    let source = board(&mut g, "Forgotten Creation");
    assert!(g.keywords(source).contains(Keywords::SKULK));
    let cards = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Hand));
    step(&mut g, Step::Upkeep);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[0].cards_drawn_this_turn, 0);
    act(&mut g, Action::ChooseOptional { accept: true });
    for card in cards {
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        act(&mut g, Action::Discard { card });
    }
    settle(&mut g);
    assert!(
        cards
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(g.hand_count(P), 2);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn masterpiece_returns_tapped_after_three_discards_and_shrinks_with_new_cards() {
    let mut g = scenario(Q);
    let source = named(&mut g, P, "Geralf's Masterpiece", Zone::Graveyard);
    let a = put(&mut g, P, "Shock", Zone::Hand);
    let b = put(&mut g, P, "Island", Zone::Hand);
    priority(&mut g, P);
    reject(&mut g, activation(source, 0));
    let c = put(&mut g, P, "Forest", Zone::Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 3];
    act(&mut g, activation(source, 0));
    materials(&mut g, &[a, b, c]);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, source), (7, 7));
    assert!(g.object_view(source).tapped);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    put(&mut g, P, "Divination", Zone::Hand);
    assert_eq!(stats(&g, source), (6, 6));
}

#[test]
fn wings_bounce_the_exact_bearer_and_boon_can_attach_from_the_graveyard_at_sorcery_speed() {
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let wings = play(&mut g, "Ghostly Wings", Some(enemy));
    assert_eq!(stats(&g, enemy), (3, 3));
    assert!(g.keywords(enemy).contains(Keywords::FLYING));
    let boon = named(&mut g, P, "Gryff's Boon", Zone::Hand);
    act(&mut g, activation(wings, 0));
    materials(&mut g, &[boon]);
    assert_eq!(g.object_view(boon).zone, Zone::Graveyard);
    reject(&mut g, activation(boon, 0));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Hand);
    assert_eq!(g.object_view(wings).zone, Zone::Graveyard);
    let next = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    act(&mut g, activation(boon, 0));
    aim(&mut g, Target::Card(next));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(boon).attached_to, Some(g.object_ref(next)));
    assert_eq!(stats(&g, next), (4, 3));
    assert!(g.keywords(next).contains(Keywords::FLYING));
}

#[test]
fn militia_captain_counts_itself_rechecks_upkeep_and_grows_with_each_cultist() {
    let mut g = scenario(P);
    let unit = board(&mut g, "Hanweir Militia Captain");
    let friends = [(); 3].map(|_| board(&mut g, "Bear Cub"));
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    step(&mut g, Step::Upkeep);
    let mut short = g.clone();
    short.move_object(friends[0], Zone::Hand);
    settle(&mut short);
    assert_eq!(stats(&short, unit), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(unit).name(), "Westvale Cult Leader");
    assert_eq!(stats(&g, unit), (4, 4));
    step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(stats(&g, unit), (5, 5));
    let token = tokens(&g, P, 18164)[0];
    assert_eq!(g.object_view(token).colors, colors::WHITE | colors::BLACK);
    assert!(g.has_subtype(token, "Human") && g.has_subtype(token, "Cleric"));
    assert_eq!(stats(&g, token), (1, 1));
    g.move_object(friends[1], Zone::Graveyard);
    assert_eq!(stats(&g, unit), (4, 4));
}

#[test]
fn hope_counts_the_aura_controllers_creatures_and_checks_the_bearers_type() {
    for (name, base, first) in [
        ("Thraben Inspector", (1, 2), true),
        ("Bear Cub", (2, 2), false),
    ] {
        let mut g = scenario(P);
        let bearer = put(&mut g, Q, name, Zone::Battlefield);
        let aura = play(&mut g, "Hope Against Hope", Some(bearer));
        assert_eq!(stats(&g, bearer), base);
        assert_eq!(g.keywords(bearer).contains(Keywords::FIRST_STRIKE), first);
        for i in 1..=2 {
            board(&mut g, "Hill Giant");
            assert_eq!(stats(&g, bearer), (base.0 + i, base.1 + i));
        }
        g.move_object(aura, Zone::Graveyard);
        assert_eq!(stats(&g, bearer), base);
        assert!(!g.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    }
}

#[test]
fn humble_rechecks_power_and_investigates_even_if_the_brute_survives() {
    let mut g = scenario(P);
    let small = board(&mut g, "Hill Giant");
    let large = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    let spell = named(&mut g, P, "Humble the Brute", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(small));
    aim(&mut g, Target::Card(large));
    pay(&mut g);
    let mut protected = g.clone();
    protected.state.objects[large as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    settle(&mut protected);
    assert!(protected.on_battlefield(large));
    assert_eq!(clues(&protected, P).len(), 1);
    let mut weakened = g.clone();
    weakened.add_counter(large, CounterKind::MinusOne, 1);
    settle(&mut weakened);
    assert!(weakened.on_battlefield(large));
    assert!(clues(&weakened, P).is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(large).zone, Zone::Graveyard);
    assert_eq!(clues(&g, P).len(), 1);
}

#[test]
fn surgery_counters_a_sorcery_and_delirium_exiles_matching_copies_without_a_refill() {
    let mut g = scenario(Q);
    let sorcery = put(&mut g, Q, "Divination", Zone::Hand);
    let second = put(&mut g, Q, "Divination", Zone::Hand);
    let third = put(&mut g, Q, "Divination", Zone::Library);
    let unrelated = put(&mut g, Q, "Island", Zone::Hand);
    let answer = named(&mut g, P, "Invasive Surgery", Zone::Hand);
    cast(&mut g, sorcery, None);
    priority(&mut g, P);
    cast(&mut g, answer, Some(Target::Spell(sorcery)));
    let mut normal = g.clone();
    settle(&mut normal);
    assert_eq!(normal.object_view(sorcery).zone, Zone::Graveyard);
    assert_eq!(normal.object_view(second).zone, Zone::Hand);
    delirium(&mut g, P);
    passes(&mut g);
    assert!(g.observe(P).effect_choice.is_some());
    assert!(g.observe(Q).effect_choice.is_none());
    let object = g.object_ref(unrelated);
    reject(&mut g, Action::SelectResolutionExile { object });
    for id in [sorcery, second, third] {
        let object = g.object_ref(id);
        act(&mut g, Action::SelectResolutionExile { object });
    }
    act(&mut g, Action::FinishSearch);
    for id in [sorcery, second, third] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
}

#[test]
fn invocation_gives_the_bearer_a_tapped_attacker_with_end_of_combat_exile() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Invocation of Saint Traft", Some(creature));
    let walker = board(&mut g, "Gideon of the Trials");
    g.add_counter(walker, CounterKind::Loyalty, 5);
    g.finish_cleanup();
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: creature });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    act(&mut g, Action::ChooseEntryAttackingDefender { defender });
    let angel = tokens(&g, Q, 9835)[0];
    assert_eq!(stats(&g, angel), (4, 4));
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    assert!(g.object_view(angel).tapped);
    assert_eq!(g.declared_attackers_this_turn(Q), 1);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == angel && a.defender == Some(defender))
    );
    g.move_object(aura, Zone::Graveyard);
    g.move_object(creature, Zone::Hand);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 1);
    assert!(g.on_battlefield(angel));
    passes(&mut g);
    assert_eq!(g.state.step, Step::EndCombat);
    settle(&mut g);
    assert!(!g.on_battlefield(angel));
}

#[test]
fn jace_scries_before_drawing_bounces_or_creates_the_counter_emblem() {
    let mut g = scenario(P);
    let jace = play(&mut g, "Jace, Unraveler of Secrets", None);
    let below = put(&mut g, P, "Bear Cub", Zone::Library);
    let top = put(&mut g, P, "Shock", Zone::Library);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(g.counter_count(jace, CounterKind::Loyalty), 5);
    reject(&mut g, activation(jace, 2));
    let mut gain = g.clone();
    act(&mut gain, activation(jace, 0));
    pay_if_needed(&mut gain);
    passes(&mut gain);
    assert!(gain.observe(Q).library_choice.is_none());
    act(
        &mut gain,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut gain);
    assert_eq!(gain.object_view(below).zone, Zone::Hand);
    assert_eq!(gain.state.players[0].library.first(), Some(&top));
    assert_eq!(gain.counter_count(jace, CounterKind::Loyalty), 6);
    let mut bounce = g.clone();
    act(&mut bounce, activation(jace, 1));
    aim(&mut bounce, Target::Card(enemy));
    pay_if_needed(&mut bounce);
    settle(&mut bounce);
    assert_eq!(bounce.object_view(enemy).zone, Zone::Hand);
    assert_eq!(bounce.counter_count(jace, CounterKind::Loyalty), 3);
    g.add_counter(jace, CounterKind::Loyalty, 3);
    act(&mut g, activation(jace, 2));
    pay_if_needed(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(jace).zone, Zone::Graveyard);
    priority(&mut g, Q);
    let spell = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn scribe_mills_on_entry_and_checks_its_own_graveyard_at_the_opposing_upkeep() {
    let mut g = scenario(P);
    play(&mut g, "Manic Scribe", None);
    assert_eq!(g.state.players[1].library.len(), 5);
    let source = put(&mut g, P, "Forest", Zone::Graveyard);
    for name in ["Bear Cub", "Divination", "Shock"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.finish_cleanup();
    g.prepare_triggers();
    let mut reduced = g.clone();
    reduced.move_object(source, Zone::Hand);
    settle(&mut reduced);
    assert_eq!(reduced.state.players[1].library.len(), 5);
    settle(&mut g);
    assert_eq!(g.state.players[1].library.len(), 2);
    assert_eq!(g.state.players[0].library.len(), 8);
}

#[test]
fn machinations_shields_an_attacker_and_pings_a_blocker() {
    let mut g = scenario(P);
    let source = board(&mut g, "Nahiri's Machinations");
    let attacker = board(&mut g, "Bear Cub");
    let defender = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let red = board(&mut g, "Mountain");
    let any = board(&mut g, "Forest");
    step(&mut g, Step::BeginCombat);
    reject(&mut g, target(defender));
    aim(&mut g, Target::Card(attacker));
    settle(&mut g);
    assert!(g.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: defender,
        },
    );
    act(&mut g, Action::FinishBlockers);
    for card in [red, any] {
        act(&mut g, Action::TapMana { card });
    }
    act(&mut g, activation(source, 0));
    reject(&mut g, target(attacker));
    aim(&mut g, Target::Card(defender));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(defender).damage, 1);
    passes(&mut g);
    assert!(g.on_battlefield(attacker));
    assert_eq!(g.object_view(defender).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert!(!g.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn chaplain_and_moondrakes_exile_themselves_at_different_speeds() {
    let mut g = scenario(P);
    let chaplain = board(&mut g, "Nearheath Chaplain");
    assert!(g.keywords(chaplain).contains(Keywords::LIFELINK));
    let drakes = named(&mut g, P, "Nephalia Moondrakes", Zone::Hand);
    cast(&mut g, drakes, None);
    passes(&mut g);
    aim(&mut g, Target::Card(chaplain));
    settle(&mut g);
    for id in [drakes, chaplain] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    for id in [drakes, chaplain] {
        g.move_object(id, Zone::Graveyard);
    }
    let mut own = g.clone();
    own.state.players[0].mana = [1, 0, 0, 0, 0, 2];
    act(&mut own, activation(chaplain, 0));
    pay(&mut own);
    assert_eq!(own.object_view(chaplain).zone, Zone::Exile);
    settle(&mut own);
    assert_eq!(tokens(&own, P, 5342).len(), 2);
    let ally = board(&mut g, "Bear Cub");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    priority(&mut g, P);
    g.state.players[0].mana = [0, 2, 0, 0, 0, 4];
    reject(&mut g, activation(chaplain, 0));
    act(&mut g, activation(drakes, 0));
    pay(&mut g);
    assert_eq!(g.object_view(drakes).zone, Zone::Exile);
    settle(&mut g);
    let late = board(&mut g, "Hill Giant");
    assert!(g.keywords(ally).contains(Keywords::FLYING));
    for id in [enemy, late] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
}

#[test]
fn not_forgotten_places_a_card_in_its_owners_library_and_creates_a_spirit() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let id = put(&mut g, owner, "Bear Cub", Zone::Graveyard);
        let object = g.object_ref(id);
        let spell = named(&mut g, P, "Not Forgotten", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(id)));
        passes(&mut g);
        assert_eq!(g.actor(), Some(P));
        assert!(g.observe(Q).target_library.is_none());
        assert!(tokens(&g, P, 5342).is_empty());
        for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
            let mut choice = g.clone();
            branch(
                &mut choice,
                Action::ChooseLibraryDestination {
                    object,
                    destination,
                },
            );
            settle(&mut choice);
            let library = &choice.state.players[owner.index()].library;
            assert_eq!(
                if destination == LibraryDestination::Top {
                    library.last()
                } else {
                    library.first()
                },
                Some(&id)
            );
            assert_eq!(tokens(&choice, P, 5342).len(), 1);
        }
    }
}

#[test]
fn odric_shares_the_thirteen_printed_keywords_but_not_defender_at_opposing_combat() {
    let mut g = scenario(Q);
    let source = board(&mut g, "Odric, Lunarch Marshal");
    let donor = board(&mut g, "Bear Cub");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut granted = Keywords::NONE;
    for keyword in [
        Keywords::FIRST_STRIKE,
        Keywords::FLYING,
        Keywords::DEATHTOUCH,
        Keywords::DOUBLE_STRIKE,
        Keywords::HASTE,
        Keywords::HEXPROOF,
        Keywords::INDESTRUCTIBLE,
        Keywords::LIFELINK,
        Keywords::MENACE,
        Keywords::REACH,
        Keywords::SKULK,
        Keywords::TRAMPLE,
        Keywords::VIGILANCE,
    ] {
        granted = granted.union(keyword);
    }
    g.state.objects[donor as usize].gained_keywords = granted.union(Keywords::DEFENDER);
    step(&mut g, Step::BeginCombat);
    settle(&mut g);
    assert!(g.keywords(source).contains(granted));
    assert!(!g.keywords(source).contains(Keywords::DEFENDER));
    assert!(!g.keywords(enemy).intersects(granted));
    let late = board(&mut g, "Bear Cub");
    assert!(!g.keywords(late).intersects(granted));
    g.finish_cleanup();
    assert!(!g.keywords(source).intersects(granted));
}

#[test]
fn ongoing_investigation_observes_one_combat_batch_and_exiles_a_creature_for_another_clue() {
    let mut g = scenario(P);
    let source = board(&mut g, "Ongoing Investigation");
    let attackers = [(); 2].map(|_| board(&mut g, "Bear Cub"));
    let other = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let own = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let bad = put(&mut g, P, "Shock", Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    act(&mut g, activation(source, 0));
    for id in [other, bad] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    materials(&mut g, &[own]);
    assert_eq!(g.object_view(own).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(clues(&g, P).len(), 1);
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    for card in attackers {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(clues(&g, P).len(), 2);
}

#[test]
fn armory_search_is_private_until_the_aura_or_equipment_is_revealed() {
    let mut g = scenario(P);
    let wrong = put(&mut g, P, "Magnifying Glass", Zone::Library);
    let eligible = ["Pacifism", "Short Sword"].map(|name| put(&mut g, P, name, Zone::Library));
    let spell = named(&mut g, P, "Open the Armory", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    let mut empty = g.clone();
    act(&mut empty, Action::FinishSearch);
    assert_eq!(empty.hand_count(P), 0);
    for card in eligible {
        let mut chosen = g.clone();
        let rng = chosen.state.rng;
        act(&mut chosen, Action::ChooseSearch { card });
        if chosen.legal_actions().contains(&Action::FinishSearch) {
            act(&mut chosen, Action::FinishSearch);
        }
        settle(&mut chosen);
        assert_ne!(chosen.state.rng, rng);
        assert_eq!(chosen.object_view(card).zone, Zone::Hand);
        assert!(
            chosen
                .observe(Q)
                .known_hand
                .contains(&chosen.object_ref(card))
        );
        assert!(
            !chosen
                .observe(Q)
                .objects
                .iter()
                .any(|item| item.id == wrong)
        );
    }
}

#[test]
fn parish_blade_needs_live_delirium_but_reapers_activation_checks_it_only_before_payment() {
    let mut g = scenario(P);
    let soldier = board(&mut g, "Paranoid Parish-Blade");
    let reaper = board(&mut g, "Reaper of Flight Moonsilver");
    let victim = board(&mut g, "Hill Giant");
    assert!(g.keywords(reaper).contains(Keywords::FLYING));
    let land = put(&mut g, P, "Plains", Zone::Graveyard);
    for name in ["Shock", "Divination"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    delirium(&mut g, Q);
    reject(&mut g, activation(reaper, 0));
    assert!(!g.keywords(soldier).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, soldier), (3, 2));
    put(&mut g, P, "Bear Cub", Zone::Graveyard);
    assert!(g.keywords(soldier).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, soldier), (4, 2));
    g.state.objects[reaper as usize].tapped = true;
    act(&mut g, activation(reaper, 0));
    let object = g.object_ref(reaper);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    materials(&mut g, &[victim]);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    g.move_object(land, Zone::Hand);
    settle(&mut g);
    assert_eq!(stats(&g, reaper), (5, 4));
    assert_eq!(stats(&g, soldier), (3, 2));
    assert!(!g.keywords(soldier).contains(Keywords::FIRST_STRIKE));
    g.finish_cleanup();
    assert_eq!(stats(&g, reaper), (3, 3));
}

#[test]
fn evangel_counts_own_entries_then_disciple_drains_for_itself_and_another_creature() {
    let mut g = scenario(P);
    let unit = play(&mut g, "Pious Evangel", None);
    assert_eq!(g.state.players[0].life, 21);
    let friend = play(&mut g, "Bear Cub", None);
    assert_eq!(g.state.players[0].life, 22);
    let land = board(&mut g, "Forest");
    g.finish_cleanup();
    priority(&mut g, P);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation(unit, 0));
    // Let the Evangel start our turn under our control before paying its tap cost.
    g.finish_cleanup();
    g.finish_cleanup();
    step(&mut g, Step::Main1);
    priority(&mut g, P);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activation(unit, 0));
    materials(&mut g, &[land]);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(unit).name(), "Wayward Disciple");
    assert!(g.object_view(unit).tapped);
    assert_eq!(stats(&g, unit), (2, 4));
    for (i, id) in [friend, unit].into_iter().enumerate() {
        priority(&mut g, Q);
        let murder = put(&mut g, Q, "Murder", Zone::Hand);
        g.state.players[1].mana = [8; 6];
        cast(&mut g, murder, Some(Target::Card(id)));
        passes(&mut g);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        aim(&mut g, Target::Player(Q));
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 23 + i as i128);
        assert_eq!(g.state.players[1].life, 19 - i as i128);
    }
}

#[test]
fn pore_draws_then_untaps_up_to_two_lands_before_discarding() {
    let mut g = scenario(P);
    let top = put(&mut g, P, "Bear Cub", Zone::Library);
    let lands = [P, Q].map(|p| put(&mut g, p, "Island", Zone::Battlefield));
    for id in lands {
        g.state.objects[id as usize].tapped = true;
    }
    let spell = named(&mut g, P, "Pore Over the Pages", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.hand_count(P), 3);
    let mut none = g.clone();
    act(&mut none, Action::FinishLandSelection);
    act(&mut none, Action::Discard { card: top });
    for id in lands {
        assert!(none.object_view(id).tapped);
        let object = g.object_ref(id);
        act(&mut g, Action::SelectLand { object });
    }
    assert!(matches!(g.state.pending, Pending::EffectDiscard { .. }));
    for id in lands {
        assert!(!g.object_view(id).tapped);
    }
    act(&mut g, Action::Discard { card: top });
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(P), 2);
}

#[test]
fn rattlechains_allows_spirit_spells_during_opposing_turns_and_shepherd_bounces_own_spirits() {
    let mut g = scenario(Q);
    let spirit = put(&mut g, Q, "Mausoleum Wanderer", Zone::Battlefield);
    let bear = board(&mut g, "Bear Cub");
    let shepherd = named(&mut g, P, "Spectral Shepherd", Zone::Hand);
    let chains = named(&mut g, P, "Rattlechains", Zone::Hand);
    let giant = put(&mut g, P, "Hill Giant", Zone::Hand);
    priority(&mut g, P);
    reject(&mut g, Action::AnnounceCast { card: shepherd });
    cast(&mut g, chains, None);
    passes(&mut g);
    reject(&mut g, target(bear));
    aim(&mut g, Target::Card(chains));
    settle(&mut g);
    assert!(
        g.keywords(chains)
            .contains(Keywords::FLYING.union(Keywords::HEXPROOF))
    );
    priority(&mut g, P);
    reject(&mut g, Action::AnnounceCast { card: giant });
    let mut removed = g.clone();
    removed.move_object(chains, Zone::Hand);
    reject(&mut removed, Action::AnnounceCast { card: shepherd });
    cast(&mut g, shepherd, None);
    settle(&mut g);
    assert!(g.keywords(shepherd).contains(Keywords::FLYING));
    priority(&mut g, P);
    act(&mut g, activation(shepherd, 0));
    reject(&mut g, target(bear));
    reject(&mut g, target(spirit));
    aim(&mut g, Target::Card(shepherd));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(shepherd).zone, Zone::Hand);
    g.finish_cleanup();
    assert!(!g.keywords(chains).contains(Keywords::HEXPROOF));
}

#[test]
fn tides_make_one_tapped_zombie_per_own_instant_or_sorcery_before_the_spell_moves() {
    let mut g = scenario(P);
    for name in ["Shock", "Shock", "Divination", "Bear Cub", "Forest"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    put(&mut g, Q, "Shock", Zone::Graveyard);
    play(&mut g, "Rise from the Tides", None);
    let zombies = tokens(&g, P, 5258);
    assert_eq!(zombies.len(), 3);
    for id in zombies {
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.object_view(id).colors, colors::BLACK);
        assert!(g.object_view(id).tapped);
    }
}

#[test]
fn snapper_needs_a_noncreature_spell_and_silverstrike_requires_an_attacker() {
    let mut g = scenario(P);
    let turtle = board(&mut g, "Silburlind Snapper");
    let other = play(&mut g, "Bear Cub", None);
    let mut no_spell = g.clone();
    step(&mut no_spell, Step::BeginCombat);
    passes(&mut no_spell);
    reject(&mut no_spell, Action::Attack { card: turtle });
    let sword = put(&mut g, P, "Short Sword", Zone::Hand);
    cast(&mut g, sword, None);
    priority(&mut g, Q);
    let counter = put(&mut g, Q, "Negate", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(sword)));
    settle(&mut g);
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: turtle });
    act(&mut g, Action::FinishAttackers);
    priority(&mut g, Q);
    let answer = named(&mut g, Q, "Silverstrike", Zone::Hand);
    g.state.players[1].mana = [1, 0, 0, 0, 0, 3];
    act(&mut g, Action::AnnounceCast { card: answer });
    reject(&mut g, target(other));
    aim(&mut g, Target::Card(turtle));
    pay(&mut g);
    let mut invalid = g.clone();
    invalid.move_object(turtle, Zone::Hand);
    settle(&mut invalid);
    assert_eq!(invalid.state.players[1].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(turtle).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 23);
}

#[test]
fn awake_mills_an_opponent_then_the_nightmare_returns_transformed_and_bounces_after_combat() {
    let mut g = scenario(P);
    for _ in 0..6 {
        put(&mut g, Q, "Plains", Zone::Library);
    }
    let card = named(&mut g, P, "Startled Awake", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].library.len(), 1);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    let mut instant = g.clone();
    step(&mut instant, Step::BeginCombat);
    reject(&mut instant, activation(card, 0));
    g.state.players[0].mana = [0, 2, 0, 0, 0, 3];
    act(&mut g, activation(card, 0));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(card, Zone::Hand);
    stale.move_object(card, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(card).name(), "Persistent Nightmare");
    assert_eq!(stats(&g, card), (1, 1));
    assert!(g.keywords(card).contains(Keywords::SKULK));
    g.finish_cleanup();
    g.finish_cleanup();
    hit_player(&mut g, card);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert_eq!(
        g.object_view(card).card,
        Card::from_name("Startled Awake").unwrap()
    );
    assert_eq!(g.state.players[1].life, 19);
}

#[test]
fn stitchwing_discards_two_to_return_tapped_during_the_opponents_turn() {
    let mut g = scenario(Q);
    let skaab = named(&mut g, P, "Stitchwing Skaab", Zone::Graveyard);
    let first = put(&mut g, P, "Island", Zone::Hand);
    priority(&mut g, P);
    reject(&mut g, activation(skaab, 0));
    let second = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, activation(skaab, 0));
    materials(&mut g, &[first, second]);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.object_view(skaab).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, skaab), (3, 1));
    assert!(g.object_view(skaab).tapped);
    assert!(g.keywords(skaab).contains(Keywords::FLYING));
}

#[test]
fn tenacity_untaps_the_attacker_and_only_boosts_the_army_present_at_resolution() {
    let mut g = scenario(P);
    let attacker = board(&mut g, "Bear Cub");
    let friend = board(&mut g, "Hill Giant");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for id in [friend, enemy] {
        g.state.objects[id as usize].tapped = true;
    }
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    assert!(g.object_view(attacker).tapped);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    play(&mut g, "Tenacity", None);
    let later = board(&mut g, "Bear Cub");
    for id in [attacker, friend] {
        assert!(!g.object_view(id).tapped);
        assert!(g.keywords(id).contains(Keywords::LIFELINK));
    }
    assert_eq!(stats(&g, friend), (4, 4));
    assert!(g.object_view(enemy).tapped);
    for id in [enemy, later] {
        assert!(!g.keywords(id).contains(Keywords::LIFELINK));
        assert_eq!(stats(&g, id), (2, 2));
    }
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.state.players[1].life, 17);
    g.finish_cleanup();
    assert_eq!(stats(&g, attacker), (2, 2));
    assert!(!g.keywords(attacker).contains(Keywords::LIFELINK));
}

#[test]
fn lieutenant_counters_other_humans_on_entry_then_itself_for_each_new_ally() {
    let mut g = scenario(P);
    let human = board(&mut g, "Thraben Inspector");
    let enemy = put(&mut g, Q, "Thraben Inspector", Zone::Battlefield);
    let bear = board(&mut g, "Bear Cub");
    let source = play(&mut g, "Thalia's Lieutenant", None);
    assert_eq!(g.counter_count(human, CounterKind::PlusOne), 1);
    for id in [enemy, bear, source] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    }
    play(&mut g, "Wind Drake", None);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    let late = play(&mut g, "Town Gossipmonger", None);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(late, CounterKind::PlusOne), 0);
}

#[test]
fn ice_counts_only_instants_and_sorceries_then_bounces_nonhorrors_on_both_sides() {
    let mut g = scenario(P);
    let thing = play(&mut g, "Thing in the Ice", None);
    assert!(g.keywords(thing).contains(Keywords::DEFENDER));
    let ally = play(&mut g, "Bear Cub", None);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let horror = named(&mut g, Q, "Stitchwing Skaab", Zone::Battlefield);
    assert_eq!(g.counter_count(thing, CounterKind::Ice), 4);
    let mut bound = g.clone();
    let aura = play(&mut bound, "Bound by Moonsilver", Some(thing));
    bound.remove_all_counters(thing);
    play(&mut bound, "Divination", None);
    assert_eq!(stats(&bound, thing), (0, 4));
    assert_eq!(bound.counter_count(thing, CounterKind::Ice), 0);
    bound.move_object(aura, Zone::Graveyard);
    play(&mut bound, "Divination", None);
    assert_eq!(stats(&bound, thing), (7, 8));

    for n in (0..4).rev() {
        let name = if n % 2 == 0 { "Shock" } else { "Divination" };
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(
            &mut g,
            spell,
            (name == "Shock").then_some(Target::Player(Q)),
        );
        passes(&mut g);
        assert_eq!(g.counter_count(thing, CounterKind::Ice), n);
        assert!(g.on_battlefield(ally));
        settle(&mut g);
        assert!(g.on_battlefield(horror));
        if n > 0 {
            assert_eq!(stats(&g, thing), (0, 4));
            assert!(g.on_battlefield(other));
        }
    }
    assert_eq!(g.object_view(thing).name(), "Awoken Horror");
    assert_eq!(stats(&g, thing), (7, 8));
    for id in [ally, other] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn topplegeist_taps_on_entry_and_rechecks_delirium_at_the_opponents_upkeep() {
    let mut g = scenario(P);
    let own = board(&mut g, "Wind Drake");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let ghost = named(&mut g, P, "Topplegeist", Zone::Hand);
    cast(&mut g, ghost, None);
    passes(&mut g);
    reject(&mut g, target(own));
    aim(&mut g, Target::Card(enemy));
    settle(&mut g);
    assert!(g.keywords(ghost).contains(Keywords::FLYING));
    assert!(g.object_view(enemy).tapped);
    let mut without = g.clone();
    without.finish_cleanup();
    without.prepare_triggers();
    assert!(!without.object_view(enemy).tapped);
    assert!(without.state.stack.is_empty());
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    for name in ["Wind Drake", "Shock", "Divination"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    g.finish_cleanup();
    g.prepare_triggers();
    assert!(!g.object_view(enemy).tapped);
    reject(&mut g, target(own));
    aim(&mut g, Target::Card(enemy));
    let mut lost = g.clone();
    lost.move_object(land, Zone::Hand);
    settle(&mut lost);
    assert!(!lost.object_view(enemy).tapped);
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
}

#[test]
fn gossipmonger_requires_a_second_untapped_creature_and_the_rabble_must_attack() {
    let mut g = scenario(P);
    let source = board(&mut g, "Town Gossipmonger");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    let ally = play(&mut g, "Bear Cub", None);
    let mut bound = g.clone();
    play(&mut bound, "Bound by Moonsilver", Some(source));
    act(&mut bound, activation(source, 0));
    materials(&mut bound, &[ally]);
    settle(&mut bound);
    assert_eq!(stats(&bound, source), (1, 1));
    assert!(bound.object_view(ally).tapped && bound.object_view(source).tapped);
    act(&mut g, activation(source, 0));
    for id in [source, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    materials(&mut g, &[ally]);
    assert!(g.object_view(source).tapped);
    assert!(g.object_view(ally).tapped);
    settle(&mut g);
    assert_eq!(g.object_view(source).name(), "Incited Rabble");
    assert_eq!(stats(&g, source), (2, 3));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activation(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 3));
    g.finish_cleanup();
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (2, 3));
    step(&mut g, Step::BeginCombat);
    passes(&mut g);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
}

#[test]
fn trail_investigates_each_instant_and_sorcery_cast_only_for_its_controller() {
    let mut g = scenario(P);
    play(&mut g, "Trail of Evidence", None);
    play(&mut g, "Bear Cub", None);
    assert!(clues(&g, P).is_empty());
    play(&mut g, "Divination", None);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(clues(&g, P).len(), 2);
    assert_eq!(g.state.players[1].life, 20);
    priority(&mut g, Q);
    let counter = put(&mut g, Q, "Negate", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(spell)));
    settle(&mut g);
    assert_eq!(clues(&g, P).len(), 2);
    assert!(clues(&g, Q).is_empty());
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn geist_skulks_then_becomes_unblockable_after_connecting() {
    let mut g = scenario(P);
    let attacker = board(&mut g, "Uninvited Geist");
    let large = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let equal = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for first in [true, false] {
        step(&mut g, Step::BeginCombat);
        passes(&mut g);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        passes(&mut g);
        reject(
            &mut g,
            Action::Block {
                attacker,
                blocker: large,
            },
        );
        let block = Action::Block {
            attacker,
            blocker: equal,
        };
        if first {
            act(&mut g.clone(), block);
        } else {
            reject(&mut g, block);
        }
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(attacker).name(), "Unimpeded Trespasser");
        assert_eq!(stats(&g, attacker), (3, 3));
        assert!(g.keywords(attacker).contains(Keywords::CANT_BE_BLOCKED));
        g.finish_cleanup();
        g.finish_cleanup();
    }
    assert_eq!(g.state.players[1].life, 15);
}

#[test]
fn welcome_uses_the_live_toughness_at_resolution_and_the_actual_madness_x() {
    for (x, toughness, expected) in [
        (None, 2, P),
        (None, 3, Q),
        (Some(0), 2, Q),
        (Some(2), 3, Q),
        (Some(3), 3, P),
    ] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let spell = named(&mut g, P, "Welcome to the Fold", Zone::Hand);
        if let Some(value) = x {
            let outlet = board(&mut g, "Olivia's Dragoon");
            act(&mut g, activation(outlet, 0));
            materials(&mut g, &[spell]);
            g.state.players[0].mana = [0, 2, 0, 0, 0, 3];
            passes(&mut g);
            let object = g.object_ref(spell);
            act(
                &mut g,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            reject(&mut g, Action::ChooseX { value: 4 });
            branch(&mut g, Action::ChooseX { value });
            aim(&mut g, Target::Card(victim));
            pay(&mut g);
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            assert_eq!(g.state.stack.last().unwrap().x, x);
            assert_eq!(g.state.stack.last().unwrap().mana_value(), 4);
        } else {
            cast(&mut g, spell, Some(Target::Card(victim)));
        }
        if toughness == 3 {
            g.add_counter(victim, CounterKind::PlusOne, 1);
        }
        settle(&mut g);
        g.finish_cleanup();
        assert_eq!(g.object_view(victim).controller, expected);
    }
}
