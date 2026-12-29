pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: generic(2),
            skip: 1,
        },
        Instruction::CreateRole {
            token: Card(5321),
            subject: Subject::Source,
        },
    ])],
    ..CardRules::EMPTY
};
