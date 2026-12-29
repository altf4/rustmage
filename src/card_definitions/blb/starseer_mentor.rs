const KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::VIGILANCE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_END_STEP,
            guard: StepGuard::GainedOrLostLife,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::OpponentSacrificeDiscardOrLoseLife {
            repetitions: AmountValue::Fixed(1),
            life: 3,
        }],
    }],
    ..CardRules::EMPTY
};
