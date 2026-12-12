use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 233,-233,234
#[test]
fn stickfingers_cast_reveals_to_x_creatures_and_ludevic_copies_only_its_own_paid_exiles() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bottom = put(&mut g, p, "Bear Cub", Zone::Library);
    let noncreature = put(&mut g, p, "Mountain", Zone::Library);
    let top = put(&mut g, p, "Healer's Hawk", Zone::Library);
    let old = put(&mut g, p, "Old Stickfingers", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: old });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    resolve_one(&mut g);
    for card in [top, bottom] {
        if_legal(&mut g, Action::SelectLibrary { card });
    }
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    assert_eq!(g.object_view(bottom).zone, Zone::Graveyard);
    assert_eq!(g.object_view(noncreature).zone, Zone::Library);
    assert_eq!(stats(&g, old), (2, 2));
    let milled = put(&mut g, p, "Forest", Zone::Library);
    let ludevic = enter(&mut g, "Ludevic, Necrogenius");
    assert_eq!(g.object_view(milled).zone, Zone::Graveyard);
    let wrong = put(&mut g, p, "Serra Angel", Zone::Exile);
    g.state.players[p.index()].mana = [0, 2, 2, 0, 0, 2];
    act(
        &mut g,
        Action::AnnounceActivate {
            card: ludevic,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut g, Action::ChooseX { value: 0 });
    act(&mut g, Action::ChooseX { value: 2 });
    let select_cost = |g: &mut Game, kind: CastCostClause| {
        let costs = g.observe(p).cast_costs.expect("ordered cost transaction");
        let index = costs
            .clauses
            .iter()
            .position(|row| !row.paid && row.clause == kind)
            .expect("unpaid cost clause");
        act(
            g,
            Action::ChooseCastCost {
                clause: u16::try_from(index).unwrap(),
            },
        );
    };
    act(&mut g, Action::BeginOrderedCosts);
    select_cost(&mut g, CastCostClause::Additional);
    for id in [top, bottom] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    select_cost(&mut g, CastCostClause::Mana);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 2, 2, 0, 0, 2],
        },
    );
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(g.object_view(bottom).zone, Zone::Exile);
    resolve_one(&mut g);
    let foreign = g.object_ref(wrong);
    reject(&mut g, Action::ChooseTransformCopy { object: foreign });
    let hawk = g.object_ref(top);
    act(&mut g, Action::ChooseTransformCopy { object: hawk });
    finish(&mut g);
    assert_eq!(g.object_view(ludevic).name, "Olag, Ludevic's Hubris");
    assert!(g.object_view(ludevic).has_subtype("Zombie"));
    assert!(g.object_view(ludevic).has_subtype("Bird"));
    assert_eq!(stats(&g, ludevic), (6, 6));
    assert!(
        g.keywords(ludevic)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
}

// MID 230,238
#[test]
fn katilda_grants_humans_their_own_colors_and_rootcoil_distinguishes_graveyard_and_hand_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let katilda = put(&mut g, p, "Katilda, Dawnhart Prime", Zone::Battlefield);
    let human = put(&mut g, p, "Timberland Guide", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let green = [0, 0, 0, 0, 1, 0];
    let werewolf = put(&mut g, p.other(), "Hound Tamer", Zone::Battlefield);
    assert!(!g.can_block_pair(werewolf, katilda));
    let opposing_bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert!(g.can_block_pair(opposing_bear, katilda));
    let grantor = g.object_ref(katilda);
    reject(
        &mut g,
        Action::TapGrantedMana {
            card: human,
            grantor,
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    act(
        &mut g,
        Action::TapGrantedMana {
            card: human,
            grantor,
            production: green,
        },
    );
    assert!(g.object_view(human).tapped);
    ability_on(&mut g, katilda, 0, &[]);
    finish(&mut g);
    for id in [katilda, human, bear] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    let mut g = scenario(p);
    let creep = put(&mut g, p, "Rootcoil Creeper", Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    let burn = put(&mut g, p, "Shock", Zone::Hand);
    let growth = put(&mut g, p, "Giant Growth", Zone::Hand);
    let spell = put(&mut g, p, "Turn the Earth", Zone::Graveyard);
    let add = |ability, production| Action::ActivateMana {
        card: creep,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    let mut normal = g.clone();
    act(&mut normal, add(0, [0, 0, 0, 1, 0, 0]));
    cast(&mut normal, burn, Some(Target::Player(p.other())));
    finish(&mut normal);
    assert_eq!(normal.state.players[p.other().index()].life, 18);
    act(&mut g, add(1, [0, 0, 0, 0, 2, 0]));
    reject(&mut g, Action::AnnounceCast { card: growth });
    act(&mut g, Action::AnnounceFlashback { card: spell });
    if_legal(&mut g, Action::FinishTargets);
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    g.state.objects[creep as usize].tapped = false;
    g.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    ability_on(&mut g, creep, 2, &[spell]);
    assert_eq!(g.object_view(creep).zone, Zone::Exile);
    finish(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
}

// MID 240,249
#[test]
fn sigarda_selects_a_human_at_coven_and_socialite_uses_historical_loss_for_existing_and_new_vampires()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let sigarda = put(&mut g, p, "Sigarda, Champion of Light", Zone::Battlefield);
    let human = put(&mut g, p, "Timberland Guide", Zone::Battlefield);
    put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    assert_eq!(stats(&g, human), (2, 2));
    let hit = put(&mut g, p, "Timberland Guide", Zone::Library);
    let miss = put(&mut g, p, "Bear Cub", Zone::Library);
    attackers(&mut g, &[sigarda]);
    resolve_one(&mut g);
    reject(&mut g, Action::SelectLibrary { card: miss });
    assert!(g.observe(p.other()).library_selection.is_none());
    act(&mut g, Action::SelectLibrary { card: hit });
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    assert_eq!(g.object_view(hit).zone, Zone::Hand);
    let mut g = scenario(p);
    let old = put(&mut g, p, "Vampire Interloper", Zone::Battlefield);
    cast_card(&mut g, "Shock", Some(Target::Player(p.other())));
    finish(&mut g);
    act(&mut g, Action::Pass);
    cast_card(&mut g, "Sacred Fire", Some(Target::Player(p)));
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let socialite = enter(&mut g, "Vampire Socialite");
    assert!(g.keywords(socialite).contains(Keywords::MENACE));
    assert_eq!(g.counter_count(old, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(socialite, CounterKind::PlusOne), 0);
    let new = enter(&mut g, "Vampire Interloper");
    assert_eq!(g.counter_count(new, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(old, CounterKind::PlusOne), 1);
}

// MID 242
#[test]
fn slogurk_receives_one_counter_for_each_milled_land_and_leaves_to_recover_the_selected_lands() {
    let p = Player::P0;
    let mut g = scenario(p);
    let slug = put(&mut g, p, "Slogurk, the Overslime", Zone::Battlefield);
    let lands: Vec<_> = (0..3)
        .map(|_| put(&mut g, p, "Island", Zone::Library))
        .collect();
    cast_card(&mut g, "Eccentric Farmer", None);
    select(&mut g, Action::ChooseOptional { accept: false });
    finish(&mut g);
    assert_eq!(g.counter_count(slug, CounterKind::PlusOne), 3);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: slug,
            ability: 0,
            counter_payment: Counters::of(CounterKind::PlusOne, 3),
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.counter_count(slug, CounterKind::PlusOne), 0);
    resolve_one(&mut g);
    for &id in &lands[..2] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(&mut g, Action::FinishTargets);
    g.move_object(lands[0], Zone::Exile);
    finish(&mut g);
    assert_eq!(g.object_view(slug).zone, Zone::Hand);
    assert_eq!(g.object_view(lands[0]).zone, Zone::Exile);
    assert_eq!(g.object_view(lands[1]).zone, Zone::Hand);
    assert_eq!(g.object_view(lands[2]).zone, Zone::Graveyard);
}
