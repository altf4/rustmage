//! The M15 printings reuse these rules from the Pauper set.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn tyrants_machine_pays_four_and_taps_before_the_creature_does() {
    let p = Player::P1;
    let mut g = scenario(p);
    let machine = put(&mut g, p, "Tyrant's Machine", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let activation = Action::AnnounceActivate {
        card: machine,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activation.clone());
    g.state.players[p.index()].mana[5] = 4;
    act(&mut g, activation.clone());
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(machine).tapped);
    assert!(!g.object_view(victim).tapped);
    settle(&mut g);
    assert!(g.object_view(victim).tapped);
    g.state.players[p.index()].mana[5] = 4;
    reject(&mut g, activation);
}

#[test]
fn will_forged_golem_can_convoke_away_its_last_generic_cost_without_an_engineer() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Will-Forged Golem", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut g, cast.clone());
    let donor = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[donor as usize].summoning_sick = true;
    act(&mut g, cast);
    act(&mut g, Action::BeginConvoke);
    let object = g.object_ref(donor);
    act(
        &mut g,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut g);
    assert!(g.object_view(donor).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(stats(&g, spell), (4, 4));
    assert_ne!(g.current_kinds(spell) & ARTIFACT_KIND, 0);
}
