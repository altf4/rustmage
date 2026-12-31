use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const OTHER: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn awaken(game: &mut Game, spell: CardId, cost: ManaCost, first: Option<Target>, land: CardId) {
    let object = game.object_ref(spell);
    act(
        game,
        Action::AnnouncePrintedManaAlternative {
            object,
            face: CastFace::Normal,
            cost,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    if let Some(target) = first {
        act(game, Action::ChooseTarget { target });
    }
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn awakened(game: &Game, land: CardId, n: u64) {
    let row = game.object_view(land);
    assert_eq!(row.counters.get(CounterKind::PlusOne), n);
    assert_eq!(
        row.kinds & (CREATURE_KIND | LAND_KIND),
        CREATURE_KIND | LAND_KIND
    );
    assert!(row.has_subtype("Elemental") && row.has_subtype("Island"));
    assert!(row.keywords.contains(Keywords::HASTE));
    assert_eq!((row.power, row.toughness), (i128::from(n), i128::from(n)));
}

#[test]
fn awaken_bounce_and_tapped_destruction_resolve_each_legal_group() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Clutch of Currents", Zone::Hand);
    let creature = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let mut ordinary = game.clone();
    cast(&mut ordinary, spell, Some(Target::Card(creature)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(creature).zone, Zone::Hand);
    assert_eq!(ordinary.object_view(land).kinds, LAND_KIND);

    awaken(
        &mut game,
        spell,
        ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
        Some(Target::Card(creature)),
        land,
    );
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    awakened(&game, land, 3);
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: land })
    );
    let second = put(&mut game, PLAYER, "Clutch of Currents", Zone::Hand);
    awaken(
        &mut game,
        second,
        ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
        Some(Target::Card(land)),
        land,
    );
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).counters.get(CounterKind::PlusOne), 0);

    let mut game = scenario(PLAYER);
    let sheer = put(&mut game, PLAYER, "Sheer Drop", Zone::Hand);
    let creature = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    let untapped = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[creature as usize].tapped = true;
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let response = put(&mut game, OTHER, "Cerulean Wisps", Zone::Hand);
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::AnnounceCast { card: sheer });
    reject(
        &mut ordinary,
        Action::ChooseTarget {
            target: Target::Card(untapped),
        },
    );
    act(
        &mut ordinary,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(creature).zone, Zone::Graveyard);
    awaken(
        &mut game,
        sheer,
        ManaCost::with_symbols(5, &[ChoiceColor::White]),
        Some(Target::Card(creature)),
        land,
    );
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert!(!game.object_view(creature).tapped);
    awakened(&game, land, 3);
}

#[test]
fn awaken_draw_and_extra_turn_require_the_only_target_to_survive() {
    for (name, cost, counters) in [
        (
            "Coastal Discovery",
            ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
            4,
        ),
        (
            "Part the Waterveil",
            ManaCost::with_symbols(6, &[ChoiceColor::Blue; 3]),
            6,
        ),
    ] {
        let mut game = scenario(PLAYER);
        let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
        let spell = put(&mut game, PLAYER, name, Zone::Hand);
        let response = put(&mut game, OTHER, "Boomerang", Zone::Hand);
        let mut ordinary = game.clone();
        cast(&mut ordinary, spell, None);
        assert!(ordinary.state.stack.last().unwrap().targets.is_empty());
        settle(&mut ordinary);
        if name == "Coastal Discovery" {
            assert_eq!(
                ordinary.state.players[PLAYER.index()].cards_drawn_this_turn,
                2
            );
        } else {
            assert_eq!(ordinary.object_view(spell).zone, Zone::Exile);
            ordinary.finish_cleanup();
            assert_eq!(ordinary.state.active, PLAYER);
        }
        assert_eq!(ordinary.object_view(land).kinds, LAND_KIND);

        awaken(&mut game, spell, cost, None, land);
        let mut invalid = game.clone();
        act(&mut invalid, Action::Pass);
        cast(&mut invalid, response, Some(Target::Card(land)));
        settle(&mut invalid);
        assert_eq!(invalid.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(invalid.object_view(land).zone, Zone::Hand);
        assert_eq!(
            invalid.state.players[PLAYER.index()].cards_drawn_this_turn,
            0
        );
        invalid.finish_cleanup();
        assert_eq!(invalid.state.active, OTHER);

        settle(&mut game);
        awakened(&game, land, counters);
        if name == "Coastal Discovery" {
            assert_eq!(game.state.players[PLAYER.index()].cards_drawn_this_turn, 2);
        } else {
            assert_eq!(game.object_view(spell).zone, Zone::Exile);
            game.finish_cleanup();
            assert_eq!(game.state.active, PLAYER);
            awakened(&game, land, counters);
        }
    }
}

#[test]
fn planar_outburst_spares_land_creatures_and_awakens_after_the_sweep() {
    let mut game = scenario(PLAYER);
    let island = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let prior = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let discovery = put(&mut game, PLAYER, "Coastal Discovery", Zone::Hand);
    let outburst = put(&mut game, PLAYER, "Planar Outburst", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    let survivor = put(&mut game, OTHER, "Darksteel Colossus", Zone::Battlefield);
    awaken(
        &mut game,
        discovery,
        ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
        None,
        prior,
    );
    settle(&mut game);
    awaken(
        &mut game,
        outburst,
        ManaCost::with_symbols(5, &[ChoiceColor::White; 3]),
        None,
        island,
    );
    settle(&mut game);
    for dead in [ally, foe] {
        assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    }
    assert!(game.on_battlefield(survivor));
    awakened(&game, prior, 4);
    awakened(&game, island, 4);
}

#[test]
fn rush_of_ice_skips_one_untap_even_if_the_target_is_already_tapped() {
    let mut game = scenario(PLAYER);
    let victim = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let rush = put(&mut game, PLAYER, "Rush of Ice", Zone::Hand);
    awaken(
        &mut game,
        rush,
        ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
        Some(Target::Card(victim)),
        land,
    );
    settle(&mut game);
    awakened(&game, land, 3);
    game.finish_cleanup();
    assert!(game.object_view(victim).tapped);
    game.finish_cleanup();
    game.finish_cleanup();
    assert!(!game.object_view(victim).tapped);
}

#[test]
fn scatter_to_the_winds_awakens_against_an_uncounterable_spell() {
    let mut game = scenario(OTHER);
    let spell = put(&mut game, PLAYER, "Scatter to the Winds", Zone::Hand);
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let ordinary = put(&mut game, OTHER, "Grizzly Bears", Zone::Hand);
    let uncounterable = put(&mut game, OTHER, "Carnage Tyrant", Zone::Hand);
    let mut branch = game.clone();
    cast(&mut branch, ordinary, None);
    act(&mut branch, Action::Pass);
    cast(&mut branch, spell, Some(Target::Spell(ordinary)));
    settle(&mut branch);
    assert_eq!(branch.object_view(ordinary).zone, Zone::Graveyard);
    cast(&mut game, uncounterable, None);
    act(&mut game, Action::Pass);
    awaken(
        &mut game,
        spell,
        ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
        Some(Target::Spell(uncounterable)),
        land,
    );
    settle(&mut game);
    awakened(&game, land, 3);
    assert!(game.on_battlefield(uncounterable));
}

#[test]
fn encircling_fissure_prevents_the_target_opponents_combat_damage() {
    let mut game = scenario(OTHER);
    let attacker = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    let blocked = put(&mut game, OTHER, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let spell = put(&mut game, PLAYER, "Encircling Fissure", Zone::Hand);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [attacker, blocked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    awaken(
        &mut game,
        spell,
        ManaCost::with_symbols(4, &[ChoiceColor::White]),
        Some(Target::Player(OTHER)),
        land,
    );
    settle(&mut game);
    awakened(&game, land, 2);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: blocked,
        },
    );
    act(&mut game, Action::FinishBlockers);
    let life = game.state.players[PLAYER.index()].life;
    pass_pair(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].life, life);
    assert_eq!(game.object_view(blocker).damage, 0);
    assert_eq!(game.object_view(blocked).damage, 2);
}

#[test]
fn ondu_rising_grants_lifelink_separately_to_each_declared_attacker() {
    let mut game = scenario(PLAYER);
    let ordinary = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    let rising = put(&mut game, PLAYER, "Ondu Rising", Zone::Hand);
    awaken(
        &mut game,
        rising,
        ManaCost::with_symbols(4, &[ChoiceColor::White]),
        None,
        land,
    );
    settle(&mut game);
    awakened(&game, land, 4);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [ordinary, land] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    for _ in 0..2 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.iter().all(|row| row.targets.is_empty()));
    settle(&mut game);
    for card in [ordinary, land] {
        assert!(game.keywords(card).contains(Keywords::LIFELINK));
    }
}
