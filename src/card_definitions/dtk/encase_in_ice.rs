pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Colors(colors::RED | colors::GREEN),
    })),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::Tap(
        Subject::Attached,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::Colors(colors::RED | colors::GREEN)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
