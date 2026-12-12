//! Rules scenarios for the white and blue cards of Kamigawa: Neon Dynasty.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target_card(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn attack_through_damage(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::FinishBlockers);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn reconfigure_equipment_attach_and_detach_at_printed_cost() {
    let p = Player::P1;
    for (name, attach, price, blue, printed, host_stats) in [
        ("Cloudsteel Kirin", 0, 5, 0, (3, 2), (2, 2)),
        ("Lion Sash", 1, 2, 0, (1, 1), (2, 2)),
        ("Acquisition Octopus", 0, 2, 0, (2, 2), (2, 2)),
        ("Armguard Familiar", 0, 4, 0, (2, 1), (4, 3)),
        ("The Reality Chip", 0, 2, 1, (0, 4), (2, 2)),
    ] {
        let mut g = scenario(p);
        let eq = put(&mut g, p, name, Zone::Battlefield);
        let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        assert_eq!(stats(&g, eq), printed, "{name}");
        g.state.players[p.index()].mana = [0, blue, 0, 0, 0, price - 1];
        reject(&mut g, activate(eq, attach));
        g.state.players[p.index()].mana[5] += 1;
        act(&mut g, activate(eq, attach));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(rival),
            },
        );
        target_card(&mut g, host);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(eq).kinds, 16, "{name}");
        assert_eq!(stats(&g, host), host_stats);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if name == "Cloudsteel Kirin" {
            assert!(g.object_view(host).keywords.contains(Keywords::FLYING));
            g.state.players[p.index()].life = 0;
            assert!(g.outcome().is_none());
            g.state.players[p.index()].life = 20;
        }
        if name == "The Reality Chip" {
            let top = put(&mut g, p, "Island", Zone::Library);
            assert_eq!(g.visible_library_top(p, p), Some(g.object_ref(top)));
            assert_eq!(g.visible_library_top(p.other(), p), None);
            act(&mut g, Action::PlayLand { card: top });
            assert!(g.on_battlefield(top));
        }
        g.state.players[p.index()].mana = [0, blue, 0, 0, 0, price];
        act(&mut g, activate(eq, attach + 1));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(eq).kinds, 17);
        assert_eq!(g.object_view(eq).attached_to, None);
        assert_eq!(stats(&g, host), (2, 2));
    }
}

#[test]
fn lion_sash_counts_only_exiled_permanents_and_gives_its_bearer_the_bonus() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sash = put(&mut g, p, "Lion Sash", Zone::Battlefield);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(sash), g.object_ref(host)));
    for (name, expected) in [("Opt", (2, 2)), ("Island", (3, 3)), ("Hill Giant", (4, 4))] {
        let grave = put(&mut g, p.other(), name, Zone::Graveyard);
        act(&mut g, activate(sash, 0));
        target_card(&mut g, grave);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(grave).zone, Zone::Exile);
        assert_eq!(stats(&g, host), expected);
    }
}

#[test]
fn acquisition_octopus_draws_for_combat_damage_from_either_body() {
    let p = Player::P1;
    for attached in [false, true] {
        let mut g = scenario(p);
        let octopus = put(&mut g, p, "Acquisition Octopus", Zone::Battlefield);
        let attacker = if attached {
            let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            assert!(g.attach_equipment(g.object_ref(octopus), g.object_ref(bear)));
            bear
        } else {
            octopus
        };
        let top = put(&mut g, p, "Island", Zone::Library);
        attack_through_damage(&mut g, attacker);
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand);
        assert_eq!(g.state.players[p.other().index()].life, 18);
    }
}

#[test]
fn ward_on_equipment_and_each_granted_ward_charge_the_opposing_caster_separately() {
    let equipment = Card::from_name("Armguard Familiar").unwrap();
    let caster = Player::P1;
    let defender = caster.other();
    let mut game = scenario(caster);
    let host = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let first = spawn(&mut game, defender, equipment, Zone::Battlefield);
    let second = spawn(&mut game, caster, equipment, Zone::Battlefield);
    for source in [first, second] {
        assert!(game.attach_equipment(game.object_ref(source), game.object_ref(host)));
    }
    let mut targeted_equipment = game.clone();
    let removal = put(&mut targeted_equipment, caster, "Disenchant", Zone::Hand);
    cast(&mut targeted_equipment, removal, Some(Target::Card(first)));
    let intrinsic = targeted_equipment.state.stack.last().unwrap();
    assert_eq!(intrinsic.kind, StackKind::TriggeredAbility { ability: 0 });
    assert_eq!(intrinsic.controller, defender);
    assert!(intrinsic.attachment_trigger.is_none());
    assert_eq!(targeted_equipment.state.stack.len(), 2);

    let bounce = put(&mut game, caster, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(host)));
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    let mut grantors: Vec<_> = game.state.stack[1..]
        .iter()
        .map(|trigger| {
            assert_eq!(trigger.controller, defender);
            trigger.attachment_trigger.as_ref().unwrap().grantor.card
        })
        .collect();
    grantors.sort_unstable();
    assert_eq!(grantors, vec![first, second]);
    for do_pay in [true, false] {
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(caster));
        assert_eq!(
            game.observe(caster)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            2
        );
        if do_pay {
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
    }
    assert!(game.state.stack.is_empty());
    assert!(game.on_battlefield(host));
    assert_eq!(game.object_view(bounce).zone, Zone::Graveyard);
}

#[path = "neo_cards_white_blue/brilliant_restoration.rs"]
mod brilliant_restoration;

#[path = "neo_cards_white_blue/invoke_justice.rs"]
mod invoke_justice;

#[path = "neo_cards_white_blue/light_paws.rs"]
mod light_paws;

#[path = "neo_cards_white_blue/anchor_to_reality.rs"]
mod anchor_to_reality;

#[path = "neo_cards_white_blue/awakened_awareness.rs"]
mod awakened_awareness;

#[path = "neo_cards_white_blue/guardians_of_oboro.rs"]
mod guardians_of_oboro;

#[path = "neo_cards_white_blue/jin_gitaxias.rs"]
mod jin_gitaxias;

#[path = "neo_cards_white_blue/replication_specialist.rs"]
mod replication_specialist;

#[path = "neo_cards_white_blue/thousand_faced_shadow.rs"]
mod thousand_faced_shadow;

#[path = "neo_cards_white_blue/discover_the_impossible.rs"]
mod discover_the_impossible;

#[path = "neo_cards_white_blue/mindlink_mech.rs"]
mod mindlink_mech;

#[test]
fn futurist_operative_changes_type_and_unblockability_when_tapped() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Futurist Operative", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(g.has_subtype(source, "Ninja"));
    assert_eq!(stats(&g, source), (3, 4));
    g.state.objects[source as usize].tapped = true;
    assert!(g.has_subtype(source, "Human") && g.has_subtype(source, "Citizen"));
    assert!(!g.has_subtype(source, "Ninja"));
    assert!(!g.can_block_pair(blocker, source));
    assert_eq!(stats(&g, source), (1, 1));
    act(&mut g, activate(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.has_subtype(source, "Ninja") && !g.has_subtype(source, "Citizen"));
    assert!(g.can_block_pair(blocker, source));
}

#[path = "neo_cards_white_blue/combat.rs"]
mod combat;

#[path = "neo_cards_white_blue/spells.rs"]
mod spells;

#[path = "neo_cards_white_blue/kyodai.rs"]
mod kyodai;

#[path = "neo_cards_white_blue/sagas.rs"]
mod sagas;

#[path = "neo_cards_white_blue/ancestral_katana.rs"]
mod ancestral_katana;

#[path = "neo_cards_white_blue/moonsnare_prototype.rs"]
mod moonsnare_prototype;

#[path = "neo_cards_white_blue/tameshi.rs"]
mod tameshi;

#[path = "neo_cards_white_blue/choices.rs"]
mod choices;

#[path = "neo_cards_white_blue/attachments_planeswalkers.rs"]
mod attachments_planeswalkers;

#[path = "neo_cards_white_blue/interaction.rs"]
mod interaction;
