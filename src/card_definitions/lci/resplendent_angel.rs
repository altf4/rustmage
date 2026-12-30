// Count gross life gained, including gains during the opponent's turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 5),
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5569), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 3])),
        &[
            Instruction::grow(Subject::Source, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::LIFELINK,
            },
        ],
    )],
    ..CardRules::EMPTY
};
