const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 0,
    },
    keywords: Keywords::MENACE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        equipment: Some(BONUS),
        attached_subtype: Some("Pirate"),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Pirate"),
            StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUnattachedFromPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
