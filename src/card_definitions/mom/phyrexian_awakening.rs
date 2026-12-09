const VIGILANCE: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledSubtypeKeywords {
        subtype: "Phyrexian",
        keywords: Keywords::VIGILANCE,
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: VIGILANCE,
    extras: &CardExtras {
        static_ability_groups: VIGILANCE,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(4),
        }],
    }],
    ..CardRules::EMPTY
};
