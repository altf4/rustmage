//! Exercise printed Strive costs independently of the mana cost descriptors.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;
pub(super) fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}
pub(super) fn group(g: &mut Game, name: &str, ids: &[CardId]) {
    let card = put(g, P, name, Zone::Hand);
    let targets = ids.iter().copied().map(Target::Card).collect::<Vec<_>>();
    announce(g, card, &targets);
}
pub(super) fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn each_combat_trick_charges_for_each_extra_target_and_expires_separately() {
    for (name, base, extra, boost, keywords) in [
        (
            "Aerial Formation",
            [0, 1, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 2],
            (1, 1),
            Keywords::FLYING,
        ),
        (
            "Ajani's Presence",
            [1, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 2],
            (1, 1),
            Keywords::INDESTRUCTIBLE,
        ),
        (
            "Colossal Heroics",
            [0, 0, 0, 0, 1, 2],
            [0, 0, 0, 0, 1, 1],
            (2, 2),
            Keywords::NONE,
        ),
        (
            "Cruel Feeding",
            [0, 0, 1, 0, 0, 0],
            [0, 0, 1, 0, 0, 2],
            (1, 0),
            Keywords::LIFELINK,
        ),
        (
            "Desperate Stand",
            [1, 0, 0, 1, 0, 0],
            [1, 0, 0, 1, 0, 0],
            (2, 0),
            Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
        ),
        (
            "Phalanx Formation",
            [1, 0, 0, 0, 0, 2],
            [1, 0, 0, 0, 0, 1],
            (0, 0),
            Keywords::DOUBLE_STRIKE,
        ),
        (
            "Rouse the Mob",
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 1, 0, 2],
            (2, 0),
            Keywords::TRAMPLE,
        ),
    ] {
        verify_cost(name, "Bear Cub", base, extra, false);
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let left = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for id in [first, second, left] {
            g.state.objects[id as usize].tapped = true;
        }
        group(&mut g, name, &[left, first, second]);
        g.move_object(left, Zone::Hand);
        g.move_object(left, Zone::Battlefield);
        settle(&mut g);
        for id in [first, second] {
            assert_eq!(stats(&g, id), (2 + boost.0, 2 + boost.1), "{name}");
            assert_eq!(g.keywords(id), keywords, "{name}");
            assert_eq!(
                g.object_view(id).tapped,
                name != "Colossal Heroics",
                "{name}"
            );
        }
        assert_eq!(stats(&g, left), (2, 2));
        assert_eq!(g.keywords(left), Keywords::NONE);
        cleanup(&mut g);
        for id in [first, second] {
            assert_eq!(stats(&g, id), (2, 2));
            assert_eq!(g.keywords(id), Keywords::NONE);
        }
    }
}

#[test]
fn flare_blocks_neither_untargeted_nor_later_turn_defenders() {
    verify_cost(
        "Blinding Flare",
        "Bear Cub",
        [0, 0, 0, 1, 0, 0],
        [0, 0, 0, 1, 0, 0],
        false,
    );
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let first = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
    let third = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    group(&mut g, "Blinding Flare", &[first, second]);
    settle(&mut g);
    assert!(!g.can_block_pair(first, attacker));
    assert!(!g.can_block_pair(second, attacker));
    assert!(g.can_block_pair(third, attacker));
    cleanup(&mut g);
    // The same blockers defend again on our next turn.
    cleanup(&mut g);
    assert_eq!(g.state.active, P);
    assert!(g.can_block_pair(first, attacker));
    assert!(g.can_block_pair(second, attacker));
}

pub(super) fn verify_cost(
    name: &str,
    recipient: &str,
    base: [u32; 6],
    extra: [u32; 6],
    allies_only: bool,
) {
    let mut setup = scenario(P);
    let spell = put(&mut setup, P, name, Zone::Hand);
    let first = put(&mut setup, P, recipient, Zone::Battlefield);
    let second = put(&mut setup, P, recipient, Zone::Battlefield);
    let third = put(&mut setup, P, recipient, Zone::Battlefield);
    let foe = put(&mut setup, Q, recipient, Zone::Battlefield);
    let land = put(&mut setup, Q, "Forest", Zone::Battlefield);
    for count in 0..=3usize {
        let mut g = setup.clone();
        g.state.players[P.index()].mana =
            std::array::from_fn(|i| base[i] + extra[i] * count.saturating_sub(1) as u32);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, target(land));
        assert!(g.legal_actions().contains(&Action::FinishTargets), "{name}");
        assert_eq!(
            g.legal_actions().contains(&target(foe)),
            !allies_only,
            "{name}"
        );
        for id in [first, second, third].into_iter().take(count) {
            act(&mut g, target(id));
            reject(&mut g, target(id));
        }
        if count == 1 || count == 2 {
            reject(&mut g, target(third));
        }
        act(&mut g, Action::FinishTargets);
        pay(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6], "{name} {count}");
        if count == 0 {
            if name == "Polymorphous Rush" {
                // The untargeted choice is made even for an empty target list.
                act(&mut g, Action::Pass);
                act(&mut g, Action::Pass);
                let object = g.object_ref(foe);
                act(&mut g, Action::ChooseEffectObject { object });
            }
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        }
    }
    for i in 0..5 {
        if extra[i] == 0 {
            continue;
        }
        let mut g = setup.clone();
        let mut pool = std::array::from_fn(|i| base[i] + extra[i]);
        pool[i] -= 1;
        pool[5] += 1;
        g.state.players[P.index()].mana = pool;
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, target(first));
        reject(&mut g, target(second));
    }
}

#[test]
fn omniscience_waives_only_the_base_mana_cost_and_strive_keeps_the_printed_mana_value() {
    let mut g = scenario(P);
    put(&mut g, P, "Omniscience", Zone::Battlefield);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Ajani's Presence", Zone::Hand);
    for (mana, can_add) in [
        ([0; 6], false),
        ([0, 0, 0, 0, 0, 3], false),
        ([1, 0, 0, 0, 0, 2], true),
    ] {
        let mut branch = g.clone();
        branch.state.players[P.index()].mana = mana;
        act(
            &mut branch,
            Action::AnnounceFree {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
            },
        );
        act(&mut branch, target(first));
        if can_add {
            act(&mut branch, target(second));
        } else {
            reject(&mut branch, target(second));
        }
        act(&mut branch, Action::FinishTargets);
        pay(&mut branch);
        assert_eq!(branch.state.stack.last().unwrap().mana_value(), 1);
        assert_eq!(
            branch.state.players[P.index()].mana,
            if can_add { [0; 6] } else { mana }
        );
        settle(&mut branch);
        assert_eq!(stats(&branch, first), (3, 3));
        assert_eq!(
            stats(&branch, second),
            if can_add { (4, 4) } else { (3, 3) }
        );
        assert_eq!(
            branch.keywords(second).contains(Keywords::INDESTRUCTIBLE),
            can_add
        );
    }
}
