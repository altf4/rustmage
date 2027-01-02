//! Choices, replacement effects and resolution-time checks for existing definitions.
use crate::{
    flows::announce_activation,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn elder_rechecks_its_last_enchantment_when_the_trigger_resolves() {
    let mut g = scenario(P);
    let anthem = put(&mut g, P, "Glorious Anthem", Battlefield);
    let elder = put(&mut g, P, "Lagonna-Band Elder", Hand);
    cast(&mut g, elder, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.players[0].life, 20);
    let mut lost = g.clone();
    let disenchant = put(&mut lost, P, "Disenchant", Hand);
    cast(&mut lost, disenchant, Some(Target::Card(anthem)));
    settle(&mut lost);
    assert_eq!(lost.object_view(anthem).zone, Graveyard);
    assert_eq!(lost.state.players[0].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
}

#[test]
fn last_breath_rechecks_power_before_exile_and_life_gain() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Battlefield);
    let spell = put(&mut g, P, "Last Breath", Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(giant));
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    let mut larger = g.clone();
    larger.add_counter(bear, CounterKind::PlusOne, 1);
    settle(&mut larger);
    assert!(larger.on_battlefield(bear));
    assert_eq!(larger.state.players[1].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Exile);
    assert_eq!(g.state.players[1].life, 24);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn optional_entry_effects_can_be_declined_after_choosing_the_target() {
    for (name, owner, selected, start, end, tap) in [
        (
            "Leonin Snarecaster",
            Q,
            "Bear Cub",
            Battlefield,
            Battlefield,
            true,
        ),
        ("Mnemonic Wall", P, "Shock", Graveyard, Hand, false),
        (
            "Wild Celebrants",
            Q,
            "Mind Stone",
            Battlefield,
            Graveyard,
            false,
        ),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, owner, selected, start);
        let card = put(&mut g, P, name, Hand);
        cast(&mut g, card, None);
        passes(&mut g);
        if name == "Mnemonic Wall" {
            assert!(g.keywords(card).contains(Keywords::DEFENDER));
        }
        aim(&mut g, Target::Card(id));
        passes(&mut g);
        assert_eq!(g.actor(), Some(P));
        for accept in [false, true] {
            let mut trial = g.clone();
            branch(&mut trial, Action::ChooseOptional { accept });
            settle(&mut trial);
            assert_eq!(
                trial.object_view(id).zone,
                if accept { end } else { start },
                "{name}"
            );
            assert_eq!(trial.object_view(id).tapped, accept && tap, "{name}");
        }
    }
}

#[test]
fn hippocamp_has_flash_and_can_untap_only_another_friendly_creature() {
    let mut g = scenario(Q);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    g.tap_objects_as(P, &[ally, other]);
    let card = put(&mut g, P, "Breaching Hippocamp", Hand);
    let slow = put(&mut g, P, "Bear Cub", Hand);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: slow });
    cast(&mut g, card, None);
    passes(&mut g);
    reject(&mut g, target(card));
    reject(&mut g, target(other));
    aim(&mut g, Target::Card(ally));
    settle(&mut g);
    assert!(!g.object_view(ally).tapped);
    assert!(g.object_view(other).tapped);
    assert_eq!(g.state.active, Q);
}

#[test]
fn chimera_scries_privately_before_its_controllers_instant_only() {
    let mut g = scenario(P);
    let creature = put(&mut g, P, "Prescient Chimera", Battlefield);
    assert!(g.keywords(creature).contains(Keywords::FLYING));
    let top = put(&mut g, P, "Island", Library);
    let their_spell = put(&mut g, Q, "Shock", Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, their_spell, Some(Target::Player(P)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    let own = put(&mut g, P, "Shock", Hand);
    cast(&mut g, own, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 20);
    assert!(g.observe(Q).library_choice.is_none());
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 1);
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].library.first(), Some(&top));
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn scholar_gains_the_actual_amount_lost_after_replacement() {
    let mut g = scenario(P);
    let scholar = put(&mut g, P, "Scholar of Athreos", Battlefield);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    announce_activation(&mut g, scholar, 0);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut prevented = g.clone();
    put(&mut prevented, Q, "Enduring Angel", Battlefield);
    prevented.state.players[1].life = 1;
    settle(&mut prevented);
    assert_eq!(prevented.state.players[0].life, 20);
    assert_eq!(prevented.state.players[1].life, 3);
    put(&mut g, P, "Bloodletter of Aclazotz", Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn a_regenerated_creatures_controller_still_loses_life_to_hemlock() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    for name in ["Necrobite", "Sip of Hemlock"] {
        let spell = put(&mut g, P, name, Hand);
        cast(&mut g, spell, Some(Target::Card(bear)));
        settle(&mut g);
    }
    assert!(g.on_battlefield(bear));
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn kiss_prevents_the_bearer_from_activating_a_granted_nonmana_ability() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let aura = put(&mut g, P, "Burning Anger", Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    let grant = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    assert!(g.legal_actions().contains(&grant));
    let kiss = put(&mut g, P, "Viper's Kiss", Hand);
    cast(&mut g, kiss, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (1, 1));
    reject(&mut g, grant.clone());
    g.move_object(kiss, Graveyard);
    branch(&mut g, grant);
    aim(&mut g, Target::Player(Q));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn downfall_destroys_a_planeswalker_and_fade_exiles_either_permanent_kind() {
    let mut g = scenario(P);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Mind Stone", Battlefield);
    let enchantment = put(&mut g, Q, "Glorious Anthem", Battlefield);
    let down = put(&mut g, P, "Hero's Downfall", Hand);
    act(&mut g, Action::AnnounceCast { card: down });
    reject(&mut g, target(artifact));
    aim(&mut g, Target::Card(walker));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Graveyard);
    let fade = put(&mut g, P, "Fade into Antiquity", Hand);
    act(&mut g, Action::AnnounceCast { card: fade });
    reject(&mut g, target(bear));
    for (chosen, left) in [(artifact, enchantment), (enchantment, artifact)] {
        let mut trial = g.clone();
        aim(&mut trial, Target::Card(chosen));
        pay(&mut trial);
        settle(&mut trial);
        assert_eq!(trial.object_view(chosen).zone, Exile);
        assert!(trial.on_battlefield(left));
    }
}

#[test]
fn commune_can_keep_one_creature_from_a_public_reveal() {
    let mut g = scenario(P);
    let rest = ["Island", "Shock", "Holy Strength", "Hill Giant"]
        .map(|name| put(&mut g, P, name, Library));
    let bear = put(&mut g, P, "Bear Cub", Library);
    let spell = put(&mut g, P, "Commune with the Gods", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    for player in [P, Q] {
        let reveal = g.observe(player).library_selection.unwrap();
        assert!(reveal.public);
        assert_eq!(reveal.remaining.len(), 5);
    }
    branch(&mut g, Action::SelectLibrary { card: bear });
    reject(&mut g, Action::SelectLibrary { card: rest[2] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Hand);
    for card in rest {
        assert_eq!(g.object_view(card).zone, Graveyard);
    }
    assert_eq!(g.library_card_count(P), 8);
}
