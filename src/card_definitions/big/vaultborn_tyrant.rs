pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::SourceOr(
                &EntryPredicate::CreaturePowerAtLeast(4),
            )),
            &[Instruction::gain_life(3), Instruction::draw(1)],
        ),
        TriggeredAbility::on_departure(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                nontoken: true,
                ..DepartureRule::DIES
            },
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions::ARTIFACT,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
