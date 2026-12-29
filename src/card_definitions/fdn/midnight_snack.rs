// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::LifeGainedThisTurn,
        )],
    )],
    ..CardRules::EMPTY
};
