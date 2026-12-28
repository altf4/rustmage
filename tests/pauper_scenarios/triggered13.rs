//! Permanent and spell subtypes, including combat against changelings.
use crate::flows::{advance, attack, choose_targets, resolve};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn subtype_protection_stops_damage_and_disallows_matching_blockers() {
    for (name, source) in [
        ("Grave Bramble", "Diregraf Ghoul"),
        ("Kitsune Riftwalker", "Bloodghast"),
        ("Midnight Duelist", "Bishop's Soldier"),
        ("Nath's Buffoon", "Llanowar Elves"),
        ("Shoreline Raider", "Frontline War-Rager"),
        ("Warren-Scourge Elf", "Goblin Piker"),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, source, Zone::Battlefield);
        let blocker = put(&mut g, Q, name, Zone::Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        resolve(&mut g);
        assert!(g.on_battlefield(blocker), "{name}");
        assert_eq!(g.object_view(blocker).damage, 0, "{name}");
        assert_eq!(g.state.players[P.index()].life, 20);

        let mut reverse = scenario(P);
        let card = put(&mut reverse, P, name, Zone::Battlefield);
        let changeling = put(&mut reverse, Q, "Woodland Changeling", Zone::Battlefield);
        let bear = put(&mut reverse, Q, "Bear Cub", Zone::Battlefield);
        advance(&mut reverse, |g| g.state.pending == Pending::Attackers);
        if name == "Grave Bramble" {
            assert!(reverse.keywords(card).contains(Keywords::DEFENDER));
            reject(&mut reverse, Action::Attack { card });
        } else {
            act(&mut reverse, Action::Attack { card });
            act(&mut reverse, Action::FinishAttackers);
            advance(&mut reverse, |g| g.state.pending == Pending::Blockers);
            reject(
                &mut reverse,
                Action::Block {
                    attacker: card,
                    blocker: changeling,
                },
            );
            act(
                &mut reverse,
                Action::Block {
                    attacker: card,
                    blocker: bear,
                },
            );
        }
    }
}

#[test]
fn riftwalker_rejects_arcane_even_from_its_controller() {
    let mut g = scenario(P);
    let protected = put(&mut g, P, "Kitsune Riftwalker", Zone::Battlefield);
    let valid = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Unnatural Speed", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    choose_targets(&mut g, &[Target::Card(valid)]);
    pay(&mut g);
    resolve(&mut g);
    assert!(g.keywords(valid).contains(Keywords::HASTE));
    assert!(!g.keywords(protected).contains(Keywords::HASTE));
}
