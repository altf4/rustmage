use crate::{
    activation,
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn colorless(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 0, 0, 0, 1],
    }
}

#[test]
fn wastes_can_target_itself_and_nonbasics_of_either_controller_but_cannot_fund_itself() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let wastes = put(&mut g, p, "Encroaching Wastes", Battlefield);
        let basic = put(&mut g, p.other(), "Forest", Battlefield);
        let ours = put(&mut g, p, "Hallowed Fountain", Battlefield);
        let theirs = put(&mut g, p.other(), "Mutavault", Battlefield);
        g.state.players[p.index()].mana = [0; 6];
        let mut tap = g.clone();
        branch(&mut tap, colorless(wastes));
        assert_eq!(tap.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
        assert!(tap.object_view(wastes).tapped);
        g.state.objects[ours as usize].tapped = true;
        g.state.players[p.index()].mana[5] = 3;
        reject(&mut g, activation(wastes, 1));
        g.state.players[p.index()].mana[5] = 4;
        branch(&mut g, activation(wastes, 1));
        reject(&mut g, target_card(basic));
        for land in [ours, theirs, wastes] {
            let mut child = g.clone();
            aim(&mut child, Target::Card(land));
            pay(&mut child);
            assert_eq!(child.object_view(wastes).zone, Graveyard);
            assert_eq!(child.state.players[p.index()].mana, [0; 6]);
            settle(&mut child);
            assert_eq!(child.object_view(land).zone, Graveyard);
            assert_eq!(child.object_view(basic).zone, Battlefield);
            assert_eq!(
                child
                    .object_view(if land == ours { theirs } else { ours })
                    .zone,
                Battlefield
            );
        }
    }
}

#[test]
fn mutavault_can_pay_for_itself_and_becomes_a_summoning_sick_sliver_land() {
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Mutavault", Hand);
    act(&mut g, Action::PlayLand { card: vault });
    assert_eq!(g.object_view(vault).kinds, LAND_KIND);
    g.state.players[0].mana = [0; 6];
    let mut tapped = g.clone();
    branch(&mut tapped, colorless(vault));
    assert_eq!(tapped.state.players[0].mana, [0, 0, 0, 0, 0, 1]);
    branch(&mut tapped, activation(vault, 1));
    pay(&mut tapped);
    settle(&mut tapped);
    assert!(tapped.object_view(vault).tapped);
    assert_eq!(stats(&tapped, vault), (2, 2));

    g.state.players[0].mana[5] = 1;
    branch(&mut g, activation(vault, 1));
    pay(&mut g);
    settle(&mut g);
    let view = g.object_view(vault);
    assert_eq!(view.kinds, LAND_KIND | CREATURE_KIND);
    assert!(!view.tapped);
    assert!(view.has_subtype("Sliver") && view.has_subtype("Dragon") && view.has_subtype("Goat"));
    assert_eq!(stats(&g, vault), (2, 2));
    reject(&mut g, colorless(vault));
    put(&mut g, P, "Predatory Sliver", Battlefield);
    put(&mut g, Q, "Predatory Sliver", Battlefield);
    assert_eq!(stats(&g, vault), (3, 3));
    let mut fresh = g.clone();
    advance(&mut fresh, |g| g.state.pending == Pending::Attackers);
    reject(&mut fresh, Action::Attack { card: vault });
    put(&mut g, P, "Blur Sliver", Battlefield);
    assert!(g.legal_actions().contains(&colorless(vault)));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    branch(&mut g, Action::Attack { card: vault });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 17);
    g.finish_cleanup();
    let land = g.object_view(vault);
    assert_eq!(land.kinds, LAND_KIND);
    assert!(!land.has_subtype("Sliver"));
    assert!(!g.keywords(vault).contains(Keywords::HASTE));
}

#[test]
fn vial_needs_no_tap_can_help_an_enemy_and_makes_a_single_point_lethal() {
    for controller in [P, Q] {
        let mut g = scenario(P);
        let vial = put(&mut g, P, "Vial of Poison", Battlefield);
        let mage = put(&mut g, controller, "Prodigal Pyromancer", Battlefield);
        let target = put(&mut g, controller.other(), "Aegis Turtle", Battlefield);
        g.state.objects[vial as usize].tapped = true;
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        branch(&mut g, activation(vial, 0));
        reject(&mut g, target_card(vial));
        aim(&mut g, Target::Card(mage));
        pay(&mut g);
        assert_eq!(g.object_view(vial).zone, Graveyard);
        let mut blink = g.clone();
        blink.move_object(mage, Exile);
        blink.move_object(mage, Battlefield);
        settle(&mut blink);
        assert!(!blink.keywords(mage).contains(Keywords::DEATHTOUCH));
        settle(&mut g);
        assert!(g.keywords(mage).contains(Keywords::DEATHTOUCH));
        if controller == Q {
            act(&mut g, Action::Pass);
        }
        branch(&mut g, activation(mage, 0));
        aim(&mut g, Target::Card(target));
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Graveyard);
        g.finish_cleanup();
        assert!(!g.keywords(mage).contains(Keywords::DEATHTOUCH));
    }
}

#[test]
fn resonator_copies_a_friendly_trigger_with_a_new_target_and_preserves_the_original() {
    let mut g = scenario(P);
    let resonator = put(&mut g, P, "Strionic Resonator", Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Battlefield));
    let rod = put(&mut g, P, "Rod of Ruin", Battlefield);
    branch(&mut g, activation(rod, 0));
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    reject(&mut g, activation(resonator, 0));
    settle(&mut g);
    let caster = put(&mut g, P, "Thoughtweft Lieutenant", Hand);
    cast(&mut g, caster, None);
    reject(&mut g, activation(resonator, 0));
    passes(&mut g);
    aim(&mut g, Target::Card(first));
    let original = g.state.stack.last().unwrap().id;
    let mut enemy = g.clone();
    enemy.change_controller(enemy.object_ref(resonator), Q);
    act(&mut enemy, Action::Pass);
    reject(&mut enemy, activation(resonator, 0));
    branch(&mut g, activation(resonator, 0));
    aim(&mut g, Target::Stack(original));
    pay(&mut g);
    assert!(g.object_view(resonator).tapped);
    g.move_object(resonator, Graveyard);
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::Retarget { .. })
    });
    assert!(g.retarget_view().unwrap().item.is_copy);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    passes(&mut g);
    assert_eq!(stats(&g, second), (3, 3));
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(g.state.stack[0].id, original);
    settle(&mut g);
    for card in [first, second] {
        assert_eq!(stats(&g, card), (3, 3));
        assert!(g.keywords(card).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn resonator_gives_elite_arcanist_two_links_one_exact_price_and_two_free_casts() {
    let mut g = scenario(P);
    let resonator = put(&mut g, P, "Strionic Resonator", Battlefield);
    let [mage, shock, draw] =
        ["Elite Arcanist", "Shock", "Think Twice"].map(|n| put(&mut g, P, n, Hand));
    cast(&mut g, mage, None);
    passes(&mut g);
    let trigger = g.state.stack.last().unwrap().id;
    branch(&mut g, activation(resonator, 0));
    aim(&mut g, Target::Stack(trigger));
    pay(&mut g);
    for id in [shock, draw] {
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::EffectChoice { .. })
        });
        assert!(g.observe(Q).effect_choice.is_none());
        let object = g.object_ref(id);
        branch(&mut g, Action::SelectResolutionExile { object });
    }
    assert_eq!(g.observe(Q).linked_exile.len(), 2);
    reject(&mut g, activation(mage, 0));
    g.state.objects[mage as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation(mage, 0));
    g.state.players[0].mana[5] = 3;
    branch(&mut g, activation(mage, 0));
    assert_eq!(g.observe(P).announcing.unwrap().x, Some(3));
    reject(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(mage).tapped);
    g.move_object(mage, Graveyard);
    passes(&mut g);
    let copies = g.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 2);
    for card in [draw, shock] {
        let object = *copies
            .iter()
            .find(|c| g.object_view(c.card).card == g.object_view(card).card)
            .unwrap();
        assert_ne!(object.card, card);
        branch(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        if card == shock {
            aim(&mut g, Target::Player(Q));
        }
        if g.state.announcing.is_some() {
            pay(&mut g);
        }
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert_eq!((cast.method, cast.payment), (CastMethod::Free, [0; 6]));
    }
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        branch(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    for card in [draw, shock] {
        assert_eq!(g.object_view(card).zone, Exile);
    }
}
