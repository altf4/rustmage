use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const KATANA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksAlone,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost {
                        generic: 1,
                        colored: [0; 6],
                    })],
                    1,
                ),
                Instruction::ReflexiveForEntering { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::AttachSourceTo(AttachmentRecipient::Entering)],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn paying_for_a_solo_attack_creates_a_new_untargeted_attachment_trigger() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Goldvein Pick").unwrap(), &KATANA)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let pick = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let attacker = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert!(decline.object_view(pick).attached_to.is_none());
    let saved = g.snapshot();
    let cost = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayResolutionMana { .. }))
        .unwrap();
    let idx = g.legal_actions().iter().position(|a| *a == cost).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), idx).unwrap();
    act(&mut g, cost);
    assert_eq!(g.snapshot(), indexed.snapshot());
    let trigger = g.state.stack.last().unwrap();
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.entering_object, Some(g.object_ref(attacker)));
    indexed.move_object(attacker, Zone::Hand);
    indexed.move_object(attacker, Zone::Battlefield);
    settle(&mut indexed);
    assert!(indexed.object_view(pick).attached_to.is_none());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(
        g.object_view(pick).attached_to,
        Some(g.object_ref(attacker))
    );
}

const BOTH: Stats = Stats {
    power: 1,
    toughness: 1,
};
const SCALE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ScalingModifier {
            subject: ScalingSubject::AttachedCreature,
            value: StatValue::ControlledCreaturesOrVehicles,
            stats: BOTH,
        })],
    }],
    ..CardRules::EMPTY
};
const COUNTERS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ScalingModifier {
            subject: ScalingSubject::AttachedCreature,
            value: StatValue::SourceCounters(CounterKind::PlusOne),
            stats: BOTH,
        })],
    }],
    ..SCALE
};
#[test]
fn attachment_scaling_uses_its_own_controller_and_its_own_counters() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Goldvein Pick").unwrap(), &SCALE),
        (Card::from_name("Swiftfoot Boots").unwrap(), &COUNTERS),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let pick = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let bearer = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let vehicle = put(&mut g, p, "Mobile Homestead", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(pick), g.object_ref(bearer)));
    assert!(g.attach_equipment(g.object_ref(boots), g.object_ref(bearer)));
    g.add_counter(bearer, CounterKind::PlusOne, 1);
    g.add_counter(boots, CounterKind::PlusOne, 2);
    assert_eq!(stats(&g, bearer), (7, 7));
    act(
        &mut g,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let object = g.object_ref(own);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert!(g.is_creature(vehicle) && g.has_subtype(vehicle, "Vehicle"));
    assert_eq!(stats(&g, bearer), (7, 7));
    g.move_object(own, Zone::Hand);
    assert_eq!(stats(&g, bearer), (6, 6));
    assert!(g.unattach(g.object_ref(boots)));
    assert_eq!(stats(&g, bearer), (4, 4));
}

const RESTORE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(16 | 32)],
    ),
    ..CardRules::EMPTY
};
#[test]
fn graveyard_union_returns_artifact_lands_and_only_uses_preexisting_aura_hosts() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RESTORE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Graveyard);
    let artifact_creature = put(&mut g, p, "Gingerbrute", Zone::Graveyard);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let simple = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let mut empty = g.clone();
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert!(empty.on_battlefield(artifact_creature));
    assert_eq!(empty.object_view(aura).zone, Zone::Graveyard);
    let host = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let incoming = g.object_ref(artifact_creature);
    reject(&mut g, Action::ChooseAuraAttachment { object: incoming });
    let object = g.object_ref(host);
    act(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert!(g.on_battlefield(land) && g.on_battlefield(artifact_creature));
    assert!(g.object_view(land).tapped);
    assert_eq!(g.object_view(simple).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
}
