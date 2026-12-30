pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::AttackingCreatures),
            power: 1,
            toughness: 1,
        }],
    }],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
