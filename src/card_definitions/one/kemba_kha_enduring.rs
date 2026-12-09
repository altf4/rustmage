const EQUIPPED: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EquippedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 0,
            nontoken: false,
            subtype: Some("Cat"),
            include_source: true,
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 16,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Equipment"),
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::AttachTargetEquipmentToEntering],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [2, 0, 0, 0, 0, 0],
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(5332),
            amount: 1,
            tapped: false,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, EQUIPPED)],
    }],
    extras: &CardExtras {
        live_static_effects: &[EQUIPPED],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
