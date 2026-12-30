//! Played Eldritch Moon green and multicolor rules.
use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const HORROR: Card = Card::from_catalogue_id(15992);
const SPIDER: Card = Card::from_catalogue_id(8115);
const TAMIYO_EMBLEM: Card = Card::from_catalogue_id(18022);

fn played(game: &mut Game, player: Player, name: &str, zone: Zone) -> CardId {
    let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
    spawn(game, player, card, zone)
}

fn cast_new(game: &mut Game, player: Player, name: &str) -> CardId {
    let id = played(game, player, name, Zone::Hand);
    cast(game, id, None);
    id
}

fn enter(game: &mut Game, player: Player, name: &str) -> CardId {
    let id = cast_new(game, player, name);
    settle(game);
    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    id
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_to(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
        if ready(game) {
            return;
        }
        match game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(game, |a| matches!(a, Action::PutTrigger { .. }));
            }
            ref other => panic!("unexpected choice {other:?}"),
        }
    }
    panic!("decision did not arrive");
}

fn drain(game: &mut Game) {
    advance_to(game, |g| {
        g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
    });
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn draws(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].cards_drawn_this_turn
}

fn stat(game: &Game, id: CardId) -> (i128, i128) {
    let view = game.object_view(id);
    (view.power, view.toughness)
}

fn token_ids(game: &Game, player: Player, token: Card) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == token)
        .collect()
}

fn begin_attacks(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
}

fn attackers(game: &mut Game, cards: &[CardId]) {
    begin_attacks(game);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn to_blockers(game: &mut Game) {
    advance_to(game, |g| g.state.pending == Pending::Blockers);
}

fn block(game: &mut Game, blocker: CardId, attacker: CardId) {
    act(game, Action::Block { blocker, attacker });
}

fn delirium(game: &mut Game, player: Player) -> [CardId; 4] {
    ["Forest", "Grizzly Bears", "Shock", "Divination"]
        .map(|name| put(game, player, name, Zone::Graveyard))
}

fn fund(game: &mut Game, player: Player, mana: Mana) {
    game.state.players[player.index()].mana = mana;
}

#[test]
fn campaign_drains_once_for_each_attacker_declared_against_a_planeswalker_or_player() {
    let mut game = scenario(P);
    enter(&mut game, P, "Campaign of Vengeance");
    let pair = ["Grizzly Bears", "Bear Cub"].map(|name| put(&mut game, P, name, Zone::Battlefield));
    let walker = put(
        &mut game,
        Q,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: pair[0] });
    let defender = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: pair[1],
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    drain(&mut game);
    assert_eq!((life(&game, P), life(&game, Q)), (22, 18));
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
}

#[test]
fn evolution_sacrifices_a_creature_and_searches_up_to_the_paid_value_plus_two() {
    let mut game = scenario(P);
    let evolution = played(&mut game, P, "Eldritch Evolution", Zone::Hand);
    let opponent = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: evolution });
    let paid = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let cheap = put(&mut game, P, "Llanowar Elves", Zone::Library);
    let ceiling = put(&mut game, P, "Hill Giant", Zone::Library);
    let too_expensive = put(&mut game, P, "Serra Angel", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: evolution });
    let object = game.object_ref(opponent);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(paid);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
    pass_pair(&mut game);
    let search = game.observe(P).search_choice.unwrap();
    assert!(game.observe(Q).search_choice.is_none());
    assert!(
        search
            .cards
            .iter()
            .any(|view| view.reference.card == ceiling)
    );
    reject(
        &mut game,
        Action::ChooseSearch {
            card: too_expensive,
        },
    );
    act(&mut game, Action::ChooseSearch { card: cheap });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(game.on_battlefield(cheap));
    assert_eq!(game.object_view(evolution).zone, Zone::Exile);
}

#[test]
fn gisa_and_geralf_mill_four_and_allow_one_zombie_creature_cast_per_own_turn() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Diregraf Ghoul", Zone::Library);
    let second = put(&mut game, P, "Walking Corpse", Zone::Library);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, P, "Swamp", Zone::Library);
    let gisa = enter(&mut game, P, "Gisa and Geralf");
    for id in [first, second, other, land] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    let is_source_cast = |action: &Action, id| {
        matches!(action, Action::AnnounceSourceGraveyard { card, source, .. }
            if *card == id && source.card == gisa)
    };
    let offered = |game: &Game, id| game.legal_actions().iter().any(|a| is_source_cast(a, id));
    assert!(offered(&game, first));
    assert!(offered(&game, second));
    assert!(!offered(&game, other));
    choose(&mut game, |a| is_source_cast(a, first));
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(first));
    assert!(!offered(&game, second));
    game.finish_cleanup();
    game.finish_cleanup();
    game.begin_step(Step::Main1);
    fund(&mut game, P, [8; 6]);
    assert!(offered(&game, second));
}

#[test]
fn dryad_and_flayer_gain_delirium_from_a_private_combat_surveil() {
    let mut game = scenario(P);
    let dryad = played(&mut game, P, "Gnarlwood Dryad", Zone::Battlefield);
    let flayer = played(&mut game, P, "Grim Flayer", Zone::Battlefield);
    let types = delirium(&mut game, P);
    game.move_object(types[3], Zone::Exile);
    assert_eq!(stat(&game, dryad), (1, 1));
    assert_eq!(stat(&game, flayer), (2, 2));
    assert!(game.keywords(dryad).contains(Keywords::DEATHTOUCH));
    assert!(game.keywords(flayer).contains(Keywords::TRAMPLE));

    let sorcery = put(&mut game, P, "Divination", Zone::Library);
    let top = put(&mut game, P, "Forest", Zone::Library);
    let next = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let blocker = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    attackers(&mut game, &[flayer]);
    to_blockers(&mut game);
    block(&mut game, blocker, flayer);
    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, |g| g.state.pending == Pending::Damage);
    let damage = game.damage_assignment_range().unwrap();
    assert_eq!(damage.source, game.object_ref(flayer));
    assert_eq!(damage.target, Target::Card(blocker));
    assert_eq!(damage.minimum, 1);
    act(
        &mut game,
        Action::AssignDamage {
            target: damage.target,
            amount: damage.minimum,
        },
    );
    advance_to(&mut game, |g| g.observe(P).library_choice.is_some());
    assert_eq!(life(&game, Q), 19);
    assert!(game.observe(Q).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: sorcery,
            destination: LibraryDestination::Graveyard,
        },
    );
    for card in [next, top] {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut game);
    assert_eq!(game.object_view(sorcery).zone, Zone::Graveyard);
    assert_eq!(stat(&game, dryad), (3, 3));
    assert_eq!(stat(&game, flayer), (4, 4));
    game.move_object(sorcery, Zone::Exile);
    assert_eq!(stat(&game, dryad), (1, 1));
}

#[test]
fn hamlet_captain_and_herons_grace_champion_buff_other_current_humans() {
    let mut game = scenario(P);
    let captain = played(&mut game, P, "Hamlet Captain", Zone::Battlefield);
    let human = put(&mut game, P, "Elite Vanguard", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Elite Vanguard", Zone::Battlefield);
    let champion = played(&mut game, P, "Heron's Grace Champion", Zone::Hand);

    attackers(&mut game, &[captain]);
    drain(&mut game);
    assert_eq!(stat(&game, captain), (2, 2));
    assert_eq!(stat(&game, human), (3, 2));
    assert_eq!(stat(&game, foreign), (2, 1));
    assert_eq!(stat(&game, bear), (2, 2));

    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    game.begin_step(Step::Main1);
    act(&mut game, Action::Pass);
    fund(&mut game, P, [8; 6]);
    cast(&mut game, champion, None);
    settle(&mut game);
    assert_eq!(stat(&game, champion), (3, 3));
    assert_eq!(stat(&game, captain), (3, 3));
    assert_eq!(stat(&game, human), (3, 2));
    for id in [champion, captain, human] {
        assert!(game.keywords(id).contains(Keywords::LIFELINK));
    }
    assert!(!game.keywords(foreign).contains(Keywords::LIFELINK));
    let arriving = put(&mut game, P, "Elite Vanguard", Zone::Battlefield);
    assert!(!game.keywords(arriving).contains(Keywords::LIFELINK));
}

fn animate_kindred_human(game: &mut Game, core: CardId) {
    assert!(!game.is_creature(core));
    assert!(game.object_view(core).has_subtype("Human"));
    announce_activation(game, core, 1);
    pay_if_needed(game);
    drain(game);
    assert!(game.is_creature(core));
}

#[test]
fn hamlet_captain_buffs_a_kindred_human_before_it_animates() {
    let mut game = scenario(P);
    let captain = played(&mut game, P, "Hamlet Captain", Zone::Battlefield);
    let core = put(&mut game, P, "Firdoch Core", Zone::Battlefield);

    attackers(&mut game, &[captain]);
    drain(&mut game);
    assert_eq!(stat(&game, captain), (2, 2));
    fund(&mut game, P, [0, 0, 0, 0, 0, 4]);
    animate_kindred_human(&mut game, core);
    assert_eq!(stat(&game, core), (5, 5));
}

#[test]
fn herons_grace_champion_buffs_a_kindred_human_before_it_animates() {
    let mut game = scenario(P);
    let core = put(&mut game, P, "Firdoch Core", Zone::Battlefield);
    let champion = enter(&mut game, P, "Heron's Grace Champion");
    assert_eq!(stat(&game, champion), (3, 3));

    animate_kindred_human(&mut game, core);
    assert_eq!(stat(&game, core), (5, 5));
    assert!(game.keywords(core).contains(Keywords::LIFELINK));
}

#[test]
fn mercurial_geists_pump_on_their_controllers_cast_and_expire() {
    let mut game = scenario(P);
    let geists = enter(&mut game, P, "Mercurial Geists");
    assert!(game.keywords(geists).contains(Keywords::FLYING));
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let enemy = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(Q)));
    drain(&mut game);
    assert_eq!(stat(&game, geists), (4, 3));
    act(&mut game, Action::Pass);
    cast(&mut game, enemy, Some(Target::Player(P)));
    drain(&mut game);
    assert_eq!(stat(&game, geists), (4, 3));
    game.finish_cleanup();
    assert_eq!(stat(&game, geists), (1, 3));
}

#[test]
fn noose_constrictor_discards_as_a_cost_and_each_paid_pump_expires() {
    let mut game = scenario(P);
    let noose = played(&mut game, P, "Noose Constrictor", Zone::Battlefield);
    let cards = ["Forest", "Shock"].map(|name| put(&mut game, P, name, Zone::Hand));
    assert!(game.keywords(noose).contains(Keywords::REACH));
    for (step, card) in cards.into_iter().enumerate() {
        announce_activation(&mut game, noose, 0);
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay_if_needed(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        settle(&mut game);
        let size = 3 + step as i128;
        assert_eq!(stat(&game, noose), (size, size));
    }
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: noose,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.finish_cleanup();
    assert_eq!(stat(&game, noose), (2, 2));
}

#[test]
fn permeating_mass_copies_its_last_known_form_to_a_surviving_blocker() {
    let mut game = scenario(P);
    let mass = played(&mut game, P, "Permeating Mass", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.add_counter(blocker, CounterKind::PlusOne, 1);
    let identity = game.object_ref(blocker);
    attackers(&mut game, &[mass]);
    to_blockers(&mut game);
    block(&mut game, blocker, mass);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    drain(&mut game);
    assert_eq!(game.object_view(mass).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(blocker), identity);
    assert_eq!(game.object_view(blocker).name(), "Permeating Mass");
    assert_eq!(game.object_view(blocker).damage, 1);
    assert_eq!(stat(&game, blocker), (2, 4));
}

#[test]
fn ride_down_destroys_a_blocker_and_grants_trample_only_to_its_attackers() {
    let mut game = scenario(P);
    let spell = played(&mut game, P, "Ride Down", Zone::Hand);
    let a = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let b = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    attackers(&mut game, &[a, b]);
    to_blockers(&mut game);
    block(&mut game, victim, a);
    block(&mut game, unrelated, b);
    act(&mut game, Action::FinishBlockers);
    fund(&mut game, P, [8; 6]);
    cast(&mut game, spell, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert!(game.keywords(a).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(b).contains(Keywords::TRAMPLE));
    pass_pair(&mut game);
    assert_eq!(life(&game, Q), 17);
}

#[test]
fn somberwald_stag_targets_an_opposing_creature_before_the_fight_choice() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let stag = cast_new(&mut game, P, "Somberwald Stag");
        advance_to(&mut game, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        target(&mut game, other);
        finish_targets(&mut game);
        let choice = Action::ChooseOptional { accept };
        advance_to(&mut game, |g| g.legal_actions().contains(&choice));
        act(&mut game, choice);
        settle(&mut game);
        let zone = if accept {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(game.object_view(stag).zone, zone);
        assert_eq!(game.object_view(other).zone, zone);
        assert!(game.on_battlefield(own));
    }
}

#[test]
fn spirit_of_the_hunt_flashes_in_and_fortifies_each_other_wolf_or_werewolf_once() {
    let mut game = scenario(Q);
    let changeling = put(&mut game, P, "Masked Vandal", Zone::Battlefield);
    let wolf = put(&mut game, P, "Snarling Wolf", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Snarling Wolf", Zone::Battlefield);
    act(&mut game, Action::Pass);
    let spirit = enter(&mut game, P, "Spirit of the Hunt");
    assert_eq!(stat(&game, spirit), (3, 3));
    assert_eq!(stat(&game, changeling), (1, 6));
    assert_eq!(stat(&game, wolf), (1, 4));
    assert_eq!(stat(&game, opponent), (1, 1));
    let late = put(&mut game, P, "Snarling Wolf", Zone::Battlefield);
    assert_eq!(stat(&game, late), (1, 1));
    game.finish_cleanup();
    assert_eq!(stat(&game, changeling), (1, 3));
}

#[test]
fn ulvenwald_observer_draws_for_exact_owned_four_toughness_deaths() {
    let mut game = scenario(P);
    let observer = enter(&mut game, P, "Ulvenwald Observer");
    let three = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let four = put(&mut game, P, "Giant Spider", Zone::Battlefield);
    put(&mut game, Q, "Giant Spider", Zone::Battlefield);
    let wrath = put(&mut game, P, "Day of Judgment", Zone::Hand);
    cast(&mut game, wrath, None);
    drain(&mut game);
    for id in [observer, three, four] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(draws(&game, P), 2);
    assert_eq!(draws(&game, Q), 0);
}

#[test]
fn crop_sigil_mills_optionally_and_returns_separate_graveyard_targets() {
    let mut game = scenario(P);
    let sigil = played(&mut game, P, "Crop Sigil", Zone::Battlefield);
    let [land, creature, instant, sorcery] = delirium(&mut game, P);
    let milled = put(&mut game, P, "Plains", Zone::Library);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let yes = Action::ChooseOptional { accept: true };
    advance_to(&mut game, |g| g.legal_actions().contains(&yes));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(milled).zone, Zone::Library);
    act(&mut game, yes);
    settle(&mut game);
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);

    game.begin_step(Step::Main1);
    fund(&mut game, P, [8; 6]);
    let mut below = game.clone();
    below.move_object(sorcery, Zone::Exile);
    reject(
        &mut below,
        Action::AnnounceActivate {
            card: sigil,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );

    announce_activation(&mut game, sigil, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(instant),
        },
    );
    target(&mut game, creature);
    target(&mut game, land);
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.object_view(sigil).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
}

#[test]
fn evangel_sacrifices_itself_and_only_chosen_other_non_eldrazi() {
    for extra in [false, true] {
        let mut game = scenario(P);
        let evangel = played(&mut game, P, "Emrakul's Evangel", Zone::Battlefield);
        let donor = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let changeling = put(&mut game, P, "Masked Vandal", Zone::Battlefield);
        let foreign = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        announce_activation(&mut game, evangel, 0);
        for card in [evangel, changeling, foreign] {
            let object = game.object_ref(card);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        if extra {
            let object = game.object_ref(donor);
            act(&mut game, Action::ChooseAdditionalCost { object });
        }
        act(&mut game, Action::FinishAdditionalCostGroup);
        pay_if_needed(&mut game);
        assert_eq!(game.object_view(evangel).zone, Zone::Graveyard);
        assert_eq!(game.on_battlefield(donor), !extra);
        settle(&mut game);
        let tokens = token_ids(&game, P, HORROR);
        assert_eq!(tokens.len(), 1 + usize::from(extra));
        for id in tokens {
            assert_eq!(stat(&game, id), (3, 2));
            assert!(game.has_subtype(id, "Eldrazi"));
            assert!(game.has_subtype(id, "Horror"));
        }
        assert!(game.on_battlefield(changeling));
        assert!(game.on_battlefield(foreign));
    }
}

fn choose_cost_clause(game: &mut Game, wanted: CastCostClause) {
    let clause = game
        .observe(P)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == wanted && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

fn cast_gryff_for_emerge(game: &mut Game, donor: CardId) -> CardId {
    let gryff = played(game, P, "Wretched Gryff", Zone::Hand);
    let object = game.object_ref(gryff);
    let sacrifice = game.object_ref(donor);
    act(
        game,
        Action::AnnounceEmerge {
            object,
            face: CastFace::Normal,
            sacrifice,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    act(game, Action::BeginOrderedCosts);
    choose_cost_clause(game, CastCostClause::Mana);
    pay(game);
    assert!(game.on_battlefield(donor));
    choose_cost_clause(
        game,
        CastCostClause::OriginSacrificeCreature(Some(sacrifice)),
    );
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    gryff
}

#[test]
fn influence_draws_for_a_high_value_eldrazi_creature_cast_for_emerge() {
    let mut game = scenario(P);
    enter(&mut game, P, "Emrakul's Influence");
    let low = put(&mut game, P, "Kozilek's Predator", Zone::Hand);
    cast(&mut game, low, None);
    drain(&mut game);
    assert_eq!(draws(&game, P), 0);

    fund(&mut game, P, [0, 1, 0, 0, 0, 2]);
    let gryff = cast_gryff_for_emerge(&mut game, low);
    drain(&mut game);
    assert!(game.on_battlefield(gryff));
    assert_eq!(
        draws(&game, P),
        3,
        "Gryff draws one and Influence draws two"
    );
}

#[test]
fn foul_emissary_selects_privately_and_makes_a_token_for_its_paid_emerge_sacrifice() {
    let mut game = scenario(P);
    let low = put(&mut game, P, "Island", Zone::Library);
    let middle = put(&mut game, P, "Shock", Zone::Library);
    let high = put(&mut game, P, "Opt", Zone::Library);
    let pick = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let emissary = cast_new(&mut game, P, "Foul Emissary");
    advance_to(&mut game, |g| g.observe(P).library_selection.is_some());
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: high });
    act(&mut game, Action::SelectLibrary { card: pick });
    act(&mut game, Action::FinishLibrarySelection);
    for card in [high, middle, low] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    drain(&mut game);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(pick)));
    assert_eq!(
        game.state.players[P.index()].library[..3],
        [low, middle, high]
    );

    let ordinary_donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let mut ordinary = game.clone();
    ordinary.move_object(emissary, Zone::Graveyard);
    cast_gryff_for_emerge(&mut ordinary, ordinary_donor);
    drain(&mut ordinary);
    assert!(token_ids(&ordinary, P, HORROR).is_empty());

    cast_gryff_for_emerge(&mut game, emissary);
    drain(&mut game);
    let tokens = token_ids(&game, P, HORROR);
    assert_eq!(tokens.len(), 1);
    assert_eq!(stat(&game, tokens[0]), (3, 2));
}

#[test]
fn ishkanah_makes_three_spiders_and_counts_the_live_cohort_for_life_loss() {
    let mut game = scenario(P);
    let types = delirium(&mut game, P);
    let mut below = game.clone();
    below.move_object(types[0], Zone::Exile);
    enter(&mut below, P, "Ishkanah, Grafwidow");
    assert!(token_ids(&below, P, SPIDER).is_empty());

    let ishkanah = enter(&mut game, P, "Ishkanah, Grafwidow");
    let spiders = token_ids(&game, P, SPIDER);
    assert_eq!(spiders.len(), 3);
    for &id in &spiders {
        assert_eq!(stat(&game, id), (1, 2));
        assert!(game.keywords(id).contains(Keywords::REACH));
    }
    assert!(game.keywords(ishkanah).contains(Keywords::REACH));
    put(&mut game, Q, "Giant Spider", Zone::Battlefield);
    announce_activation(&mut game, ishkanah, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut game);
    game.move_object(spiders[0], Zone::Graveyard);
    settle(&mut game);
    assert_eq!(life(&game, Q), 17);
}

#[test]
fn mournwillow_rechecks_delirium_then_restricts_live_blocker_power() {
    let mut game = scenario(P);
    let types = delirium(&mut game, P);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let big = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let willow = cast_new(&mut game, P, "Mournwillow");
    pass_pair(&mut game);
    let mut loses = game.clone();
    loses.move_object(types[0], Zone::Exile);
    drain(&mut loses);
    attackers(&mut loses, &[willow]);
    to_blockers(&mut loses);
    block(&mut loses, small, willow);

    drain(&mut game);
    assert!(game.keywords(willow).contains(Keywords::HASTE));
    game.move_object(types[0], Zone::Exile);
    attackers(&mut game, &[willow]);
    to_blockers(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: willow,
        },
    );
    block(&mut game, big, willow);
}

fn transform(game: &mut Game, id: CardId, back: &str) {
    announce_activation(game, id, 0);
    pay(game);
    settle(game);
    assert_eq!(game.object_view(id).name(), back);
}

#[test]
fn kessig_prowler_transforms_and_its_back_accepts_only_one_blocker() {
    let mut game = scenario(P);
    let prowler = played(&mut game, P, "Kessig Prowler", Zone::Battlefield);
    let bears =
        ["Bear Cub", "Grizzly Bears"].map(|name| put(&mut game, Q, name, Zone::Battlefield));
    let identity = game.object_ref(prowler);
    assert_eq!(stat(&game, prowler), (2, 1));
    transform(&mut game, prowler, "Sinuous Predator");
    assert_eq!(game.object_ref(prowler), identity);
    assert_eq!(stat(&game, prowler), (4, 4));
    attackers(&mut game, &[prowler]);
    to_blockers(&mut game);
    let mut alternative = game.clone();
    block(&mut alternative, bears[1], prowler);
    block(&mut game, bears[0], prowler);
    reject(
        &mut game,
        Action::Block {
            blocker: bears[1],
            attacker: prowler,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn both_howler_faces_refuse_smaller_blockers_and_only_chorus_makes_horrors() {
    for transformed in [false, true] {
        let mut game = scenario(P);
        let howler = played(&mut game, P, "Shrill Howler", Zone::Battlefield);
        let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let same = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        if transformed {
            transform(&mut game, howler, "Howling Chorus");
        }
        assert_eq!(stat(&game, howler), (3, if transformed { 5 } else { 1 }));
        attackers(&mut game, &[howler]);
        to_blockers(&mut game);
        reject(
            &mut game,
            Action::Block {
                blocker: small,
                attacker: howler,
            },
        );
        let mut blocked = game.clone();
        block(&mut blocked, same, howler);
        act(&mut blocked, Action::FinishBlockers);
        pass_pair(&mut blocked);
        drain(&mut blocked);
        assert!(token_ids(&blocked, P, HORROR).is_empty());

        act(&mut game, Action::FinishBlockers);
        advance_to(&mut game, |g| g.state.step == Step::CombatDamage);
        drain(&mut game);
        assert_eq!(life(&game, Q), 17);
        assert_eq!(token_ids(&game, P, HORROR).len(), usize::from(transformed));
    }
}

#[test]
fn tangleclaw_blocks_twice_both_faces_and_entangler_attacks_untapped_with_a_required_block() {
    for transformed in [false, true] {
        let mut game = scenario(Q);
        let wolf = played(&mut game, P, "Tangleclaw Werewolf", Zone::Battlefield);
        let threats = ["Grizzly Bears", "Bear Cub", "Runeclaw Bear"]
            .map(|name| put(&mut game, Q, name, Zone::Battlefield));
        if transformed {
            act(&mut game, Action::Pass);
            transform(&mut game, wolf, "Fibrous Entangler");
        }
        attackers(&mut game, &threats);
        to_blockers(&mut game);
        block(&mut game, wolf, threats[0]);
        block(&mut game, wolf, threats[1]);
        reject(
            &mut game,
            Action::Block {
                blocker: wolf,
                attacker: threats[2],
            },
        );
        act(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.len(), 2);
    }

    let mut game = scenario(P);
    let wolf = played(&mut game, P, "Tangleclaw Werewolf", Zone::Battlefield);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    transform(&mut game, wolf, "Fibrous Entangler");
    attackers(&mut game, &[wolf]);
    assert!(!game.object_view(wolf).tapped);
    to_blockers(&mut game);
    reject(&mut game, Action::FinishBlockers);
    block(&mut game, foe, wolf);
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn tamiyo_watches_exact_dealers_taps_nonlands_and_grants_free_hand_casts() {
    let mut game = scenario(P);
    let tamiyo = enter(&mut game, P, "Tamiyo, Field Researcher");
    let watched = put(&mut game, Q, "Fencing Ace", Zone::Battlefield);
    let unrelated = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, Q, "Short Sword", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    assert_eq!(game.counter_count(tamiyo, CounterKind::Loyalty), 4);

    let mut tap = game.clone();
    announce_activation(&mut tap, tamiyo, 1);
    reject(
        &mut tap,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut tap, watched);
    target(&mut tap, equipment);
    finish_targets(&mut tap);
    pay_if_needed(&mut tap);
    settle(&mut tap);
    tap.finish_cleanup();
    assert_eq!(tap.state.active, Q);
    assert!(tap.object_view(watched).tapped);
    assert!(tap.object_view(equipment).tapped);

    let mut emblem = game.clone();
    emblem.add_counter(tamiyo, CounterKind::Loyalty, 3);
    announce_activation(&mut emblem, tamiyo, 2);
    pay_if_needed(&mut emblem);
    settle(&mut emblem);
    assert_eq!(draws(&emblem, P), 3);
    assert!(
        emblem
            .observe(P)
            .objects
            .iter()
            .any(|o| o.zone == Zone::Command && o.card == TAMIYO_EMBLEM)
    );
    assert_eq!(emblem.object_view(tamiyo).zone, Zone::Graveyard);
    fund(&mut emblem, P, [0; 6]);
    let spell = put(&mut emblem, P, "Grizzly Bears", Zone::Hand);
    act(
        &mut emblem,
        Action::AnnounceFree {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay_if_needed(&mut emblem);
    settle(&mut emblem);
    assert!(emblem.on_battlefield(spell));

    announce_activation(&mut game, tamiyo, 0);
    target(&mut game, watched);
    finish_targets(&mut game);
    pay_if_needed(&mut game);
    settle(&mut game);
    game.finish_cleanup();
    attackers(&mut game, &[watched, unrelated]);
    to_blockers(&mut game);
    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, |g| g.state.step == Step::FirstStrikeDamage);
    drain(&mut game);
    assert_eq!(draws(&game, P), 1);
    pass_pair(&mut game);
    drain(&mut game);
    assert_eq!(draws(&game, P), 2);
    game.finish_cleanup();
    assert!(game.observe(P).delayed_target_events.is_none());
}

#[test]
fn ulrich_upkeep_transforms_use_prior_cast_counts_and_the_new_faces_trigger() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let wolf = put(&mut game, Q, "Ulvenwald Captive", Zone::Battlefield);
    let ulrich = cast_new(&mut game, P, "Ulrich of the Krallenhorde");
    advance_to(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    target(&mut game, bear);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(stat(&game, bear), (6, 6));

    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    drain(&mut game);
    assert_eq!(
        game.object_view(ulrich).name(),
        "Ulrich of the Krallenhorde"
    );
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    advance_to(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    assert_eq!(game.object_view(ulrich).name(), "Ulrich, Uncontested Alpha");
    assert_eq!(stat(&game, ulrich), (6, 6));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wolf),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    target(&mut game, opponent);
    finish_targets(&mut game);
    let fight = Action::ChooseOptional { accept: true };
    advance_to(&mut game, |g| g.legal_actions().contains(&fight));
    act(&mut game, fight);
    settle(&mut game);
    assert_eq!(game.object_view(opponent).zone, Zone::Graveyard);

    game.begin_step(Step::Main1);
    for _ in 0..2 {
        act(&mut game, Action::Pass);
        fund(&mut game, Q, [8; 6]);
        let shock = put(&mut game, Q, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(P)));
        settle(&mut game);
    }
    game.finish_cleanup();
    advance_to(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    target(&mut game, ulrich);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(ulrich).name(),
        "Ulrich of the Krallenhorde"
    );
    assert_eq!(stat(&game, ulrich), (8, 8));
}
