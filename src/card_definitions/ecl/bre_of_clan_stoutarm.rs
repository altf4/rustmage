// Direct typed behavior; the optional cast checks the selected spell face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING.union(Keywords::LIFELINK),
        }],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::GainedLife,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::ExileNonlandLifeFreeCast],
    )],
    ..CardRules::EMPTY
};
