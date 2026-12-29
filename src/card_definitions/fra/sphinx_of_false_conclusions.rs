// Direct Oracle behavior; the death copy uses frozen copiable source facts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::draw(1), Instruction::discard(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                nontoken: true,
                ..DepartureRule::DIES
            }),
            &[Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
