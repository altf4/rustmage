pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(3), Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtLeast(4)),
            &[Instruction::gain_life(3), Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                nontoken: true,
                ..DepartureRule::DIES
            }),
            &[Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Source,
                amount: 1,
                exceptions: CopyExceptions::ARTIFACT,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
