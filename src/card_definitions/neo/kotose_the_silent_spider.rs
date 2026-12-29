pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::graveyard(0, TargetRelation::Opponent),
            predicate: &TargetPredicate::Nonbasic,
        }),
        program: &[
            Instruction::ExileGraveTargetAndRememberSameNameSearch,
            Instruction::GrantRememberedPlayWhileSourceControlled,
        ],
    }],
    ..CardRules::EMPTY
};
