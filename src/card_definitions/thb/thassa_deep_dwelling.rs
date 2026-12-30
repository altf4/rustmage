pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::BLUE,
            minimum: 5,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::BlinkImmediatelyUnderController { tapped: false }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
