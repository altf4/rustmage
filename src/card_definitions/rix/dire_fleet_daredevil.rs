pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(
            INSTANT_OR_SORCERY,
            TargetRelation::Opponent,
        )),
        program: &[
            Instruction::ExileTargetsRemember,
            Instruction::GrantRememberedExileAnyTypeCastThenExile,
        ],
    }],
    ..CardRules::EMPTY
};
