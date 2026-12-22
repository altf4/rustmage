//! Cross-zone layer-four creature subtype grants in actual and proposed worlds.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GLOBAL_TYPES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllCreatureSubtypesAcrossZones],
    }],
    ..CardRules::EMPTY
};
const CREATURE_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    ..GLOBAL_TYPES
};
const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::Subtype("God"),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
const TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Subtype("Giant"),
        }),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 0,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FUEL: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 32,
                    subtype: None,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: true,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 1,
        ]))],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn name(value: &str) -> Card {
    Card::from_name(value).unwrap()
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn replay(g: &mut Game, action: Action) {
    let old = g.snapshot();
    let p = g.actor().unwrap();
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut branch = g.clone();
    branch.apply_index(p, revision, index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&old).unwrap();
    assert_eq!(branch.snapshot(), old);
}
fn granted(g: &Game, id: CardId) -> bool {
    ["God", "Giant", "Wizard", "Oyster"]
        .iter()
        .all(|subtype| g.has_subtype(id, subtype))
}

#[test]
fn a_provider_tracks_current_control_on_the_battlefield_and_ownership_in_other_zones() {
    let source = name("Leyline of Hope");
    let _rules = fixture_rules::activate(&[(source, &GLOBAL_TYPES)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, source, Zone::Battlefield);
    for zone in [
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
        Zone::Exile,
        Zone::Command,
    ] {
        let own = spawn(&mut g, p, Card::GrizzlyBears, zone);
        let foreign = spawn(&mut g, q, Card::GrizzlyBears, zone);
        let instant = spawn(&mut g, p, Card::Shock, zone);
        assert!(granted(&g, own));
        assert!(!granted(&g, foreign));
        assert!(!granted(&g, instant));
        assert!(g.has_subtype(own, "Bear") && !g.has_subtype(own, "Equipment"));
        if matches!(zone, Zone::Library | Zone::Hand) {
            assert!(g.observe(q).objects.iter().all(|o| o.id != own));
        }
    }
    let outside = spawn(&mut g, p, Card::GrizzlyBears, Zone::Outside);
    assert!(!granted(&g, outside));
    let face_down = spawn(&mut g, p, Card::GrizzlyBears, Zone::Exile);
    let hidden = g.object_ref(face_down);
    g.remember_face_down_exile(hidden, 1 << p.index(), None);
    assert!(!granted(&g, face_down) && !g.has_subtype(face_down, "Bear"));
    let rival = spawn(&mut g, q, Card::HillGiant, Zone::Battlefield);
    assert!(!granted(&g, rival));
    let steal = put(&mut g, p, "Confiscate", Zone::Hand);
    cast(&mut g, steal, Some(Target::Card(rival)));
    settle(&mut g);
    assert!(granted(&g, rival));
    g.move_object(steal, Zone::Graveyard);
    assert!(!granted(&g, rival));
    let stolen = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let exact = g.object_ref(stolen);
    g.change_controller(exact, q);
    assert!(!granted(&g, stolen));
    g.phase_out_batch(&[stolen]);
    assert_eq!(g.object_view(stolen).zone, Zone::PhasedOut);
    for viewer in [p, q] {
        let observation = g.observe(viewer);
        let phased = observation
            .objects
            .iter()
            .find(|object| object.reference == exact)
            .unwrap();
        assert!(!phased.has_subtype("God"));
    }
    g.phase_in_for_untap(q);
    assert_eq!(g.object_ref(stolen), exact);
    assert!(!granted(&g, stolen));
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    assert!(granted(&g, bear));
    g.move_object(source, Zone::Exile);
    assert!(!granted(&g, bear));
}

#[test]
fn the_proposed_spell_face_and_caster_decide_the_grant_when_casting_an_opponents_card() {
    let leyline = name("Leyline of Hope");
    let _rules = fixture_rules::activate(&[(leyline, &GLOBAL_TYPES)]);
    for caster in [Player::P0, Player::P1] {
        let p = Player::P0;
        let mut g = scenario(caster);
        spawn(&mut g, p, leyline, Zone::Battlefield);
        let id = put(&mut g, caster.other(), "Bear Cub", Zone::Exile);
        assert_eq!(granted(&g, id), caster.other() == p);
        let object = g.object_ref(id);
        g.grant_exile_play_permission(caster, object, false);
        replay(&mut g, Action::AnnounceExile { card: id });
        pay(&mut g);
        assert_eq!(g.object_view(id).controller, caster);
        assert_eq!(granted(&g, id), caster == p);
        settle(&mut g);
        assert_eq!(granted(&g, id), caster == p);
    }
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, leyline, Zone::Battlefield);
    let modal = put(&mut g, p, "Runescale Stormbrood", Zone::Hand);
    let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
    assert!(granted(&g, modal));
    act(&mut g, Action::Pass);
    cast(&mut g, shock, Some(Target::Player(p)));
    act(&mut g, Action::Pass);
    replay(&mut g, Action::AnnounceOmen { card: modal });
    assert!(!granted(&g, modal));
    choose(&mut g, |a| matches!(a, Action::ChooseTarget { .. }));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(modal).zone, Zone::Library);
    assert!(granted(&g, modal));
}

#[test]
fn library_searches_stay_private_and_graveyard_targets_recheck_the_live_provider() {
    let p = Player::P0;
    let q = p.other();
    let leyline = name("Leyline of Hope");
    let _rules = fixture_rules::activate(&[
        (leyline, &GLOBAL_TYPES),
        (Card::Divination, &SEARCH),
        (Card::Shock, &TARGET),
    ]);
    let mut g = scenario(p);
    let source = spawn(&mut g, p, leyline, Zone::Battlefield);
    let own = spawn(&mut g, p, Card::GrizzlyBears, Zone::Library);
    let other = spawn(&mut g, q, Card::GrizzlyBears, Zone::Library);
    let land = spawn(&mut g, p, Card::Forest, Zone::Library);
    let search = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, search, None);
    passes(&mut g);
    let private = g.observe(p).search_choice.unwrap();
    assert!(
        private
            .cards
            .iter()
            .any(|o| o.id == own && o.has_subtype("God"))
    );
    assert!(g.observe(q).search_choice.is_none());
    assert!(g.observe(q).objects.iter().all(|o| o.id != own));
    for id in [other, land] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    replay(&mut g, Action::ChooseSearch { card: own });
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(own).zone, Zone::Hand);
    let grave = spawn(&mut g, p, Card::GrizzlyBears, Zone::Graveyard);
    let rival = spawn(&mut g, q, Card::GrizzlyBears, Zone::Graveyard);
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    replay(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(grave),
        },
    );
    pay(&mut g);
    let mut lost = g.clone();
    lost.move_object(source, Zone::Graveyard);
    settle(&mut lost);
    assert_eq!(lost.object_view(grave).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
}

#[test]
fn a_layer_four_provider_survives_later_ability_loss_and_its_recipient_types_are_not_copiable() {
    let p = Player::P0;
    let q = p.other();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATURE_PROVIDER),
        (Card::HillGiant, &COPY),
    ]);
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let private = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    let blank = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(provider)));
    settle(&mut g);
    assert!(g.has_subtype(provider, "Citizen") && !g.has_subtype(provider, "God"));
    assert!(granted(&g, bear) && granted(&g, private));
    let later = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, later, Some(Target::Card(bear)));
    settle(&mut g);
    assert!(!g.has_subtype(bear, "God"));
    g.move_object(later, Zone::Graveyard);
    assert!(granted(&g, bear));
    let mut foreign = scenario(q);
    let original = spawn(&mut foreign, p, Card::GrizzlyBears, Zone::Battlefield);
    let recipient = put(&mut foreign, p, "Bear Cub", Zone::Battlefield);
    let hidden = put(&mut foreign, q, "Llanowar Elves", Zone::Hand);
    let copy = spawn(&mut foreign, q, Card::HillGiant, Zone::Hand);
    cast(&mut foreign, copy, None);
    passes(&mut foreign);
    let mut recipient_copy = foreign.clone();
    let object = Some(recipient_copy.object_ref(recipient));
    replay(&mut recipient_copy, Action::ChooseEntryCopy { object });
    settle(&mut recipient_copy);
    assert!(recipient_copy.has_subtype(copy, "Bear"));
    assert!(!granted(&recipient_copy, copy) && !granted(&recipient_copy, hidden));
    let object = Some(foreign.object_ref(original));
    replay(&mut foreign, Action::ChooseEntryCopy { object });
    settle(&mut foreign);
    assert!(granted(&foreign, copy) && granted(&foreign, hidden));
}

#[test]
fn the_chosen_sacrifice_must_leave_the_grant_for_a_restricted_spend() {
    let p = Player::P1;
    let source = name("Leyline of Hope");
    let fuel = name("Evolving Wilds");
    let _rules = fixture_rules::activate(&[(source, &GLOBAL_TYPES), (fuel, &FUEL)]);
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, source, Zone::Battlefield);
    let cavern = put(&mut g, p, "Cavern of Souls", Zone::Battlefield);
    g.set_entry_value(
        g.object_ref(cavern),
        EntryChoiceValue::CreatureType(CreatureType::from_name("Oyster").unwrap()),
    );
    let fuel = spawn(&mut g, p, fuel, Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let cast = Action::AnnounceCast { card: bear };
    reject(&mut g, cast.clone());
    let spare = put(&mut g, p, "Roiling Dragonstorm", Zone::Battlefield);
    reject(&mut g, cast.clone());
    let mana = Action::AnnounceMana {
        card: fuel,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 0, 1],
    };
    act(&mut g, mana);
    let required = g.object_ref(provider);
    let mut lost = g.clone();
    act(&mut lost, Action::ChooseAdditionalCost { object: required });
    pay(&mut lost);
    reject(&mut lost, cast.clone());
    let spare = g.object_ref(spare);
    replay(&mut g, Action::ChooseAdditionalCost { object: spare });
    pay(&mut g);
    replay(&mut g, cast);
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana{card,ability:1,production,..}if *card==cavern&&*production==[0,0,0,0,1,0]),
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(bear) && granted(&g, bear));
    assert_eq!(g.object_view(spare.card).zone, Zone::Graveyard);
}
