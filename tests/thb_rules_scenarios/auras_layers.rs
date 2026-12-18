//! Active layers and exact grantors for Auras.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const TASKS: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AURA),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveGrantorCounterThenDestroyIfEmpty(
            CounterKind::Task,
        )],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Task, 4)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn granted(g: &Game, id: CardId) -> Action {
    Action::AnnounceAttachedAbility {
        grantor: g.object_ref(id),
        ability: 0,
    }
}

#[test]
fn tap_ability_survives_its_own_removal_effect_and_only_the_latest_grant_applies() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &TASKS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let [first, last] = [0, 1].map(|_| {
        let aura = put(&mut g, p, "Pacifism", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(creature)));
        settle(&mut g);
        assert_eq!(g.counter_count(aura, CounterKind::Task), 4);
        aura
    });
    assert!(!g.keywords(creature).contains(Keywords::FLYING));
    let earlier = granted(&g, first);
    let later = granted(&g, last);
    reject(&mut g, later.clone());
    g.state.priority = p.other();
    reject(&mut g, earlier.clone());
    branch(&mut g, later);
    pay(&mut g);
    assert!(g.object_view(creature).tapped);
    assert_eq!(g.counter_count(last, CounterKind::Task), 4);
    let mut remaining = g.clone();
    settle(&mut remaining);
    assert_eq!(remaining.counter_count(last, CounterKind::Task), 3);
    assert_eq!(remaining.counter_count(first, CounterKind::Task), 4);

    let mut stale = g.clone();
    stale.move_object(last, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.counter_count(first, CounterKind::Task), 4);
    for count in [0, 1] {
        let mut child = g.clone();
        child.pay_counters(last, &Counters::of(CounterKind::Task, 4 - count));
        settle(&mut child);
        assert_eq!(child.object_view(last).zone, Zone::Graveyard);
        assert_eq!(child.counter_count(first, CounterKind::Task), 4);
        assert!(!child.keywords(creature).contains(Keywords::FLYING));
        child.move_object(first, Zone::Hand);
        assert!(child.keywords(creature).contains(Keywords::FLYING));
    }
}
const ENCHANTMENT: CardRules = CardRules {
    effect: Effect::Aura(one(rustmage_core::cards::authored::object(33))),
    aura: Some(AuraSpec { kinds: 33, ..AURA }),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::Enchantment,
                creature_types: &[],
                colors: &[],
                base: None,
            },
        )],
    }],
    ..CardRules::EMPTY
};

const ON_ENTRY: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AURA),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn enchantment_only_form_preserves_abilities_colors_and_the_last_attached_recipient() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Pacifism").unwrap(), &ENCHANTMENT),
        (Card::from_name("Charmed Sleep").unwrap(), &ON_ENTRY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let hawk = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let original = g.object_view(hawk);
    let first = put(&mut g, p, "Charmed Sleep", Zone::Hand);
    let second = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, first, Some(Target::Card(hawk)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    cast(&mut g, second, Some(Target::Card(hawk)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(second).attached_to, Some(original.reference));
    let enchanted = g.object_view(hawk);
    assert_eq!(enchanted.kinds, 32);
    assert_eq!(enchanted.colors, original.colors);
    assert!(!enchanted.has_subtype("Bird"));
    assert!(enchanted.keywords.contains(Keywords::FLYING));
    let mut stale = g.clone();
    stale.move_object(hawk, Zone::Exile);
    stale.move_object(hawk, Zone::Battlefield);
    settle(&mut stale);
    assert!(!stale.keywords(hawk).contains(Keywords::HEXPROOF));
    settle(&mut g);
    assert!(g.keywords(hawk).contains(Keywords::HEXPROOF));
    g.move_object(second, Zone::Hand);
    assert!(g.is_creature(hawk) && g.has_subtype(hawk, "Bird"));
    assert!(g.keywords(hawk).contains(Keywords::HEXPROOF));
}

#[test]
fn enchantment_only_effect_can_enchant_an_aura_and_retains_its_enchant_restriction() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &ENCHANTMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, p, "Combat Research", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    let setter = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, setter, Some(Target::Card(aura)));
    settle(&mut g);
    assert!(g.has_subtype(aura, "Aura"));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    assert_eq!(g.object_view(setter).attached_to, Some(g.object_ref(aura)));
    g.move_object(host, Zone::Hand);
    g.state_based_actions();
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(setter).zone, Zone::Graveyard);
}
const RETAIN: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::CopyTargetRetainingThisTrigger,
        ],
    }],
    ..CardRules::EMPTY
};
const COPY_TOKEN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
fn offer_copy(g: &mut Game, source: CardId, target: CardId) {
    let aura = put(g, Player::P0, "Combat Research", Zone::Hand);
    cast(g, aura, Some(Target::Card(target)));
    act(g, Action::Pass);
    act(g, Action::Pass);
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    crate::thb::aim(g, Target::Card(target));
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn retained_trigger_is_copiable_survives_successive_resolutions_and_ends_on_departure() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETAIN), (Card::Shock, &COPY_TOKEN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let exact = g.object_ref(source);
    g.add_counter(source, CounterKind::PlusOne, 1);
    let bear = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let goblin = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    offer_copy(&mut g, source, bear);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(source).card, Card::HillGiant);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_ref(source), exact);
    assert_eq!(g.object_view(source).card, Card::GrizzlyBears);
    assert_eq!(stats(&g, source), (3, 3));
    offer_copy(&mut g, source, goblin);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(source).card, Card::GoblinPiker);
    assert_eq!(
        g.object_view(source)
            .copied_triggers
            .unwrap()
            .templates()
            .len(),
        1
    );
    let clone = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, clone, Some(Target::Card(source)));
    settle(&mut g);
    let copy = (0..g.state.objects.len() as CardId)
        .find(|&id| g.on_battlefield(id) && g.object_view(id).is_token())
        .unwrap();
    assert_eq!(g.object_view(copy).card, Card::GoblinPiker);
    assert_eq!(g.counter_count(copy, CounterKind::PlusOne), 0);
    g.move_object(source, Zone::Graveyard);
    assert_eq!(g.object_view(source).card, Card::HillGiant);
    offer_copy(&mut g, copy, bear);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(copy).card, Card::GrizzlyBears);
    assert!(g.object_view(copy).is_token());
}
