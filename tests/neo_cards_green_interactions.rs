use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn bearer_puts_a_permanent_counter_and_temporary_trample_on_any_enchantment_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Bearer of Memory", Zone::Battlefield);
    let vanilla = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    act(&mut g, activate(bearer));
    reject(&mut g, target(vanilla));
    act(&mut g, target(enemy));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (2, 2));
    assert!(g.keywords(enemy).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
}

#[test]
fn blossom_and_commune_look_privately_at_different_counts_and_reward_only_the_printed_choices() {
    let p = Player::P1;
    for (name, count, good_name, wrong_name, decline_life) in [
        ("Blossom Prancer", 5, "Grizzly Bears", "Forest", 24),
        ("Blossom Prancer", 5, "Pacifism", "Shock", 24),
        ("Commune with Spirits", 4, "Forest", "Grizzly Bears", 20),
        ("Commune with Spirits", 4, "Pacifism", "Shock", 20),
    ] {
        let mut g = scenario(p);
        let below = put(&mut g, p, good_name, Zone::Library);
        for _ in 0..count - 2 {
            put(&mut g, p, "Shock", Zone::Library);
        }
        let wrong = put(&mut g, p, wrong_name, Zone::Library);
        let good = put(&mut g, p, good_name, Zone::Library);
        let source = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, source, None);
        pass_pair(&mut g);
        if name == "Blossom Prancer" {
            assert!(g.keywords(source).contains(Keywords::REACH));
            pass_pair(&mut g);
        }
        assert!(g.observe(p.other()).library_selection.is_none());
        reject(&mut g, Action::SelectLibrary { card: below });
        reject(&mut g, Action::SelectLibrary { card: wrong });
        let mut decline = g.clone();
        act(&mut decline, Action::FinishLibrarySelection);
        settle(&mut decline);
        assert_eq!(decline.state.players[p.index()].life, decline_life);
        assert_eq!(decline.object_view(good).zone, Zone::Library);
        act(&mut g, Action::SelectLibrary { card: good });
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        assert_eq!(g.object_view(good).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].life, 20);
        assert_eq!(g.state.players[p.index()].library.last(), Some(&below));
    }
}

#[test]
fn favor_enchants_an_uncrewed_vehicle_and_can_instead_be_channeled_from_hand() {
    let p = Player::P0;
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "Brute Suit", Zone::Battlefield);
    let pilot = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p, "Favor of Jukai", Zone::Hand);
    let mut channel = g.clone();
    act(&mut channel, activate(aura));
    reject(&mut channel, target(vehicle));
    act(&mut channel, target(pilot));
    pay(&mut channel);
    settle(&mut channel);
    assert_eq!(stats(&channel, pilot), (5, 5));
    assert!(channel.keywords(pilot).contains(Keywords::REACH));
    assert_eq!(channel.object_view(aura).zone, Zone::Graveyard);
    channel.finish_cleanup();
    assert_eq!(stats(&channel, pilot), (2, 2));
    assert!(!channel.keywords(pilot).contains(Keywords::REACH));
    cast(&mut g, aura, Some(Target::Card(vehicle)));
    settle(&mut g);
    assert!(!g.keywords(vehicle).contains(Keywords::REACH));
    act(&mut g, activate(vehicle));
    let object = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert_eq!(stats(&g, vehicle), (7, 6));
    assert!(g.keywords(vehicle).contains(Keywords::REACH));
    g.finish_cleanup();
    assert!(!g.keywords(vehicle).contains(Keywords::REACH));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(vehicle)));
}

#[test]
fn grafted_growth_grants_land_mana_and_visitors_cast_trigger_can_target_an_enemy() {
    let p = Player::P0;
    for (name, can_target_vehicle) in [("Grafted Growth", true), ("New Horizons", false)] {
        let mut g = scenario(p);
        let visitor = put(&mut g, p, "Generous Visitor", Zone::Battlefield);
        let vehicle = put(&mut g, p, "Brute Suit", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
        let aura = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(land)));
        act(&mut g, target(enemy));
        pass_pair(&mut g);
        pass_pair(&mut g);
        reject(&mut g, target(enemy));
        let recipient = if can_target_vehicle {
            vehicle
        } else {
            reject(&mut g, target(vehicle));
            visitor
        };
        act(&mut g, target(recipient));
        settle(&mut g);
        assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
        assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 1);
        act(&mut g, Action::Pass);
        let before = g.state.players[p.other().index()].mana;
        choose(
            &mut g,
            |a| matches!(a, Action::TapGrantedMana { card, grantor, production } if *card==land && grantor.card==aura && *production==[0,0,2,0,0,0]),
        );
        assert_eq!(g.state.players[p.other().index()].mana[2], before[2] + 2);
        assert!(g.object_view(land).tapped);
    }
}

#[test]
fn geothermal_kami_rewards_only_an_actual_return_to_the_enchantments_owner() {
    let p = Player::P0;
    let mut g = scenario(p);
    let stolen = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bearer of Memory", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), p);
    let kami = put(&mut g, p, "Geothermal Kami", Zone::Hand);
    cast(&mut g, kami, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let object = g.object_ref(enemy);
    reject(&mut g, Action::ChooseEffectObject { object });
    let mut decline = g.clone();
    choose(&mut decline, |a| {
        matches!(
            a,
            Action::ChooseOptional { accept: false } | Action::DeclineEffectPayment
        )
    });
    settle(&mut decline);
    assert!(decline.on_battlefield(stolen));
    assert_eq!(decline.state.players[p.index()].life, 20);
    let object = g.object_ref(stolen);
    act(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert_eq!(g.hand_count(p.other()), 1);
    assert_eq!(g.state.players[p.index()].life, 23);
}

#[test]
fn boundless_vigor_can_reward_an_opponents_shrine_and_counts_its_controllers_shrines_on_resolution()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(
        &mut g,
        p,
        "Go-Shintai of Boundless Vigor",
        Zone::Battlefield,
    );
    let other = put(&mut g, p, "Southern Air Temple", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Southern Air Temple", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::TRAMPLE));
    g.begin_step(Step::End);
    g.prepare_triggers();
    pass_pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.counter_count(enemy, CounterKind::PlusOne), 0);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    reject(&mut g, target(bear));
    act(&mut g, target(enemy));
    let mut fewer = g.clone();
    fewer.move_object(other, Zone::Exile);
    settle(&mut fewer);
    settle(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 2);
    assert_eq!(fewer.counter_count(enemy, CounterKind::PlusOne), 1);
}

#[test]
fn jukai_trainee_grows_once_when_it_blocks_or_becomes_blocked() {
    let p = Player::P0;
    for defending in [false, true] {
        let mut g = scenario(p);
        let trainee = put(
            &mut g,
            if defending { p.other() } else { p },
            "Jukai Trainee",
            Zone::Battlefield,
        );
        let bear = put(
            &mut g,
            if defending { p } else { p.other() },
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let (attacker, blocker) = if defending {
            (bear, trainee)
        } else {
            (trainee, bear)
        };
        g.begin_step(Step::BeginCombat);
        pass_pair(&mut g);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        assert_eq!(stats(&g, trainee), (2, 2));
        pass_pair(&mut g);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        settle(&mut g);
        assert_eq!(stats(&g, trainee), (3, 3));
        g.finish_cleanup();
        assert_eq!(stats(&g, trainee), (2, 2));
    }
}

#[test]
fn roaring_earth_preserves_an_existing_land_creature_type_until_its_animation_expires() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cottage = put(&mut g, p, "Restless Cottage", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: cottage,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(cottage).has_subtype("Horror"));
    let roaring = put(&mut g, p, "Roaring Earth", Zone::Hand);
    act(&mut g, activate(roaring));
    act(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, target(cottage));
    pay(&mut g);
    settle(&mut g);
    let view = g.object_view(cottage);
    assert!(view.has_subtype("Horror") && view.has_subtype("Spirit"));
    assert_eq!(stats(&g, cottage), (2, 2));
    assert!(g.keywords(cottage).contains(Keywords::HASTE));
    g.finish_cleanup();
    let view = g.object_view(cottage);
    assert!(view.has_subtype("Spirit"));
    assert!(!view.has_subtype("Horror"));
    assert_eq!(stats(&g, cottage), (2, 2));
}
