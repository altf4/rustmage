pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        }],
    }],
    ..CardRules::EMPTY
};
