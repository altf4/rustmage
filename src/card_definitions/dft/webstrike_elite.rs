// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::up_to(
            1,
            TargetRule::ManaValueExactly {
                base: &TargetRule::ARTIFACT_OR_ENCHANTMENT,
                amount: AmountValue::ChosenX,
                value: None,
            },
        ),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
        &[Instruction::ActivationX, Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
