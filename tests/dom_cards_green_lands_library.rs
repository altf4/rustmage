//! Played Dominaria green library, graveyard, and land-placement rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn card_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn finish_library(game: &mut Game) {
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

fn return_graveyard_card(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::SelectGraveyardReturn { object });
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(game, Action::FinishEffectChoice);
    }
}

#[test]
fn broken_bond_places_a_land_even_when_a_legal_target_survives_destruction() {
    let mut game = scenario(P);
    let paid_land = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: paid_land });
    let free_land = put(&mut game, P, "Island", Zone::Hand);
    let target = put(&mut game, P, "Witching Well", Zone::Battlefield);
    let guard = put(&mut game, P, "Heroic Intervention", Zone::Hand);
    cast(&mut game, guard, None);
    settle(&mut game);
    let bond = put(&mut game, P, "Broken Bond", Zone::Hand);
    cast(&mut game, bond, Some(Target::Card(target)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert!(game.observe(P).effect_choice.is_some());
    assert!(game.observe(P.other()).effect_choice.is_none());
    let object = game.object_ref(free_land);
    act(&mut game, Action::PutHandLand { object });
    assert_eq!(game.object_view(free_land).zone, Zone::Battlefield);
    assert!(!game.object_view(free_land).tapped);
}

#[test]
fn gaeas_blessing_links_targets_and_shuffles_the_actual_milled_graveyard() {
    let mut cast_game = scenario(P);
    let bless = put(&mut cast_game, P, "Gaea's Blessing", Zone::Hand);
    let own = put(&mut cast_game, P, "Bear Cub", Zone::Graveyard);
    let opposing = put(&mut cast_game, P.other(), "Mountain", Zone::Graveyard);
    let drawn = cast_game.top_library_card(P).unwrap();
    act(&mut cast_game, Action::AnnounceCast { card: bless });
    act(
        &mut cast_game,
        Action::ChooseTarget {
            target: Target::Player(P.other()),
        },
    );
    reject(&mut cast_game, card_target(own));
    act(&mut cast_game, card_target(opposing));
    finish_targets(&mut cast_game);
    pay(&mut cast_game);
    settle(&mut cast_game);
    assert_eq!(cast_game.object_view(opposing).zone, Zone::Library);
    assert_eq!(cast_game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(cast_game.object_view(drawn).zone, Zone::Hand);
    assert_eq!(cast_game.object_view(bless).zone, Zone::Graveyard);

    let mut self_mill = scenario(P);
    let old = put(&mut self_mill, P, "Bear Cub", Zone::Graveyard);
    let milled_land = put(&mut self_mill, P, "Island", Zone::Library);
    let milled_blessing = put(&mut self_mill, P, "Gaea's Blessing", Zone::Library);
    let mill = put(&mut self_mill, P, "Sweet Oblivion", Zone::Hand);
    cast(&mut self_mill, mill, Some(Target::Player(P)));
    settle(&mut self_mill);
    for card in [old, milled_land, milled_blessing, mill] {
        assert_eq!(self_mill.object_view(card).zone, Zone::Library);
    }
}

#[test]
fn kamahls_druidic_vow_applies_the_legendary_gate_and_private_x_filter() {
    let mut game = scenario(P);
    let vow = put(&mut game, P, "Kamahl's Druidic Vow", Zone::Hand);
    let legend = put(
        &mut game,
        P.other(),
        "Danitha Capashen, Paragon",
        Zone::Battlefield,
    );
    let allowed_creature = put(&mut game, P, "Slimefoot, the Stowaway", Zone::Library);
    let allowed_land = put(&mut game, P, "Island", Zone::Library);
    let too_expensive = put(&mut game, P, "Demonlord Belzenlok", Zone::Library);
    let ordinary = put(&mut game, P, "Bear Cub", Zone::Library);
    let propose = Action::AnnounceCast { card: vow };
    reject(&mut game, propose.clone());
    game.change_controller(game.object_ref(legend), P);
    act(&mut game, propose);
    act(&mut game, Action::ChooseX { value: 4 });
    pay(&mut game);
    pass_pair(&mut game);
    let choices = game.observe(P).library_selection.unwrap();
    assert_eq!(choices.remaining.len(), 4);
    assert!(!choices.public && !choices.reveal);
    assert!(game.observe(P.other()).library_selection.is_none());
    assert!(!choices.candidates.contains(&game.object_ref(ordinary)));
    reject(
        &mut game,
        Action::SelectLibrary {
            card: too_expensive,
        },
    );
    act(
        &mut game,
        Action::SelectLibrary {
            card: allowed_creature,
        },
    );
    act(&mut game, Action::SelectLibrary { card: allowed_land });
    finish_library(&mut game);
    assert_eq!(game.object_view(allowed_creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(allowed_land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(too_expensive).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).zone, Zone::Graveyard);
}

#[test]
fn llanowar_scout_places_an_extra_land_using_a_private_choice() {
    let mut game = scenario(P);
    let scout = put(&mut game, P, "Llanowar Scout", Zone::Battlefield);
    let normal = put(&mut game, P, "Forest", Zone::Hand);
    let extra = put(&mut game, P, "Mountain", Zone::Hand);
    act(&mut game, Action::PlayLand { card: normal });
    reject(&mut game, Action::PlayLand { card: extra });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: scout,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    assert!(game.object_view(scout).tapped);
    pass_pair(&mut game);
    assert!(game.observe(P.other()).effect_choice.is_none());
    let object = game.object_ref(extra);
    act(&mut game, Action::PutHandLand { object });
    assert_eq!(game.object_view(extra).zone, Zone::Battlefield);
    assert!(!game.object_view(extra).tapped);
}

#[test]
fn the_mending_recovers_creatures_then_returns_lands_and_shuffles_the_rest() {
    let mut game = scenario(P);
    let saga = put(&mut game, P, "The Mending of Dominaria", Zone::Hand);
    let older_creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let first_land = put(&mut game, P, "Island", Zone::Library);
    let first_creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    cast(&mut game, saga, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(first_creature).zone, Zone::Graveyard);
    return_graveyard_card(&mut game, older_creature);
    assert_eq!(game.object_view(older_creature).zone, Zone::Hand);
    let second_land = put(&mut game, P, "Forest", Zone::Library);
    let spell = put(&mut game, P, "Shock", Zone::Library);

    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
    pass_pair(&mut game);
    return_graveyard_card(&mut game, first_creature);
    assert_eq!(game.object_view(first_creature).zone, Zone::Hand);

    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    for land in [first_land, second_land] {
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Library);
}

#[test]
fn natures_spiral_returns_a_permanent_card_and_excludes_spells() {
    let mut game = scenario(P);
    let spiral = put(&mut game, P, "Nature's Spiral", Zone::Hand);
    let permanent = put(&mut game, P, "Forest", Zone::Graveyard);
    let spell = put(&mut game, P, "Shock", Zone::Graveyard);
    let opposing = put(&mut game, P.other(), "Bear Cub", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spiral });
    reject(&mut game, card_target(spell));
    reject(&mut game, card_target(opposing));
    act(&mut game, card_target(permanent));
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Hand);
}

#[test]
fn canonical_adventurous_impulse_and_grow_from_the_ashes_keep_their_exact_choices() {
    let mut impulse = scenario(P);
    let spell = put(&mut impulse, P, "Adventurous Impulse", Zone::Hand);
    assert_eq!(
        impulse.object_view(spell).card,
        Card::from_catalogue_id(9978)
    );
    let land = put(&mut impulse, P, "Forest", Zone::Library);
    let spell_only = put(&mut impulse, P, "Shock", Zone::Library);
    let creature = put(&mut impulse, P, "Bear Cub", Zone::Library);
    cast(&mut impulse, spell, None);
    pass_pair(&mut impulse);
    let choices = impulse.observe(P).library_selection.unwrap();
    assert!(choices.candidates.contains(&impulse.object_ref(land)));
    assert!(choices.candidates.contains(&impulse.object_ref(creature)));
    reject(&mut impulse, Action::SelectLibrary { card: spell_only });
    act(&mut impulse, Action::SelectLibrary { card: creature });
    finish_library(&mut impulse);
    for card in [spell_only, land] {
        if impulse
            .legal_actions()
            .contains(&Action::OrderLibraryBottom { card })
        {
            act(&mut impulse, Action::OrderLibraryBottom { card });
        }
    }
    assert_eq!(impulse.object_view(creature).zone, Zone::Hand);

    for kicked in [false, true] {
        let mut grow = scenario(P);
        let spell = put(&mut grow, P, "Grow from the Ashes", Zone::Hand);
        assert_eq!(grow.object_view(spell).card, Card::from_catalogue_id(1888));
        let first = put(&mut grow, P, "Island", Zone::Library);
        let second = put(&mut grow, P, "Mountain", Zone::Library);
        act(&mut grow, Action::AnnounceCast { card: spell });
        act(&mut grow, Action::ChooseKicker { pay: kicked });
        pay(&mut grow);
        pass_pair(&mut grow);
        act(&mut grow, Action::ChooseSearch { card: first });
        if kicked {
            act(&mut grow, Action::ChooseSearch { card: second });
        }
        if grow.legal_actions().contains(&Action::FinishSearch) {
            act(&mut grow, Action::FinishSearch);
        }
        assert_eq!(grow.object_view(first).zone, Zone::Battlefield);
        assert!(!grow.object_view(first).tapped);
        assert_eq!(grow.object_view(second).zone == Zone::Battlefield, kicked);
    }
}
