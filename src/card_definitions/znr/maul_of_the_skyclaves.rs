pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(
                Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            ),
            StaticAbilityFragment::attachment_stats(2, 2),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        2,
        &[ChoiceColor::White; 2],
    ))],
    ..CardRules::EMPTY
};
