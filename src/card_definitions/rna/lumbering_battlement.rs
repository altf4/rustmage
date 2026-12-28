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
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(SIZE)],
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
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            },
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
