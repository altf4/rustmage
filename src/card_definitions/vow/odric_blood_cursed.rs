pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5346),
            amount: AmountValue::DistinctControlledCreatureKeywordFamilies(&[
                Keywords::FLYING,
                Keywords::FIRST_STRIKE,
                Keywords::DOUBLE_STRIKE,
                Keywords::DEATHTOUCH,
                Keywords::HASTE,
                Keywords::HEXPROOF_ABILITIES,
                Keywords::INDESTRUCTIBLE,
                Keywords::LIFELINK,
                Keywords::MENACE,
                Keywords::REACH,
                Keywords::TRAMPLE,
                Keywords::VIGILANCE,
            ]),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
