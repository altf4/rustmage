const SIZE: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::ReturnLinkedExileCardCount,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        scaling_modifiers: &[SIZE],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, SIZE)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
                excluded_subtype: None,
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 1,
                source_only: false,
                other: true,
                nonland: false,
                tokens: Some(false),
                keywords: Keywords::NONE,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
