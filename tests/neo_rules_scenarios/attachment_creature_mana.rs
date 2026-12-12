//! Careful Cultivation grants its mana ability to a creature, including a crewed Vehicle.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MANA: [u32; 6] = [0, 0, 0, 0, 2, 0];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::AttachmentCreatureMana(
        ManaProduction::Fixed(MANA),
    )],
}];
const ENCHANT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 16,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn opposing_aura_starts_and_stops_funding_its_vehicles_controller_as_creature_type_changes() {
    let aura_card = Card::from_name("Maze's Mantle").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card, &ENCHANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = put(&mut game, player, "Broadcast Rambler", Zone::Battlefield);
    let pilot = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Bear Cub", Zone::Hand);
    let aura = put(
        &mut game,
        player.other(),
        "Maze's Mantle",
        Zone::Battlefield,
    );
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(vehicle));
    game.state.players[player.index()].mana = [0; 6];
    let tap = Action::TapGrantedMana {
        card: vehicle,
        grantor: game.object_ref(aura),
        production: MANA,
    };
    let cast_spell = Action::AnnounceCast { card: spell };
    reject(&mut game, tap.clone());
    reject(&mut game, cast_spell.clone());
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let pilot = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object: pilot });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.legal_actions().contains(&tap));
    let checkpoint = game.snapshot();
    let mut expired = game.clone();
    expired.finish_cleanup();
    assert!(!expired.is_creature(vehicle));
    reject(&mut expired, tap.clone());
    act(&mut game, cast_spell);
    let index = game.legal_actions().iter().position(|a| a == &tap).unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, tap);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[player.index()].mana, MANA);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    game.restore(&checkpoint).unwrap();
    assert!(!game.object_view(vehicle).tapped);
}

const CREATURE_BONUS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::RemoveAttachedKeywordsIf {
            condition: StatValue::AttachedPermanentIsCreature,
            keywords: Keywords::FLYING,
        },
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentIsCreature,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::MENACE,
            },
        },
    ],
}];
const CONDITIONAL_AURA: CardRules = CardRules {
    static_groups: CREATURE_BONUS,
    extras: &CardExtras {
        static_ability_groups: CREATURE_BONUS,
        ..CardExtras::EMPTY
    },
    ..ENCHANT
};
#[test]
fn creature_only_attachment_bonuses_appear_on_crew_and_expire_when_the_host_stops_being_a_creature()
{
    let p = Player::P1;
    let card = Card::from_name("Maze's Mantle").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &CONDITIONAL_AURA)]);
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "War Balloon", Zone::Battlefield);
    let pilot = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut g, p, card, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(vehicle)));
    settle(&mut g);
    assert!(!g.keywords(vehicle).contains(Keywords::MENACE));
    assert!(g.keywords(vehicle).contains(Keywords::FLYING));
    act(
        &mut g,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let crewer = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object: crewer });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert!(g.keywords(vehicle).contains(Keywords::MENACE));
    assert!(!g.keywords(vehicle).contains(Keywords::FLYING));
    let boosted = stats(&g, vehicle);
    let mut no_aura = g.clone();
    no_aura.move_object(aura, Zone::Hand);
    assert!(no_aura.keywords(vehicle).contains(Keywords::FLYING));
    let normal = stats(&no_aura, vehicle);
    assert_eq!(boosted, (normal.0 + 2, normal.1 + 2));
    g.finish_cleanup();
    assert!(!g.is_creature(vehicle));
    assert!(!g.keywords(vehicle).contains(Keywords::MENACE));
    assert!(g.keywords(vehicle).contains(Keywords::FLYING));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(vehicle)));
}
