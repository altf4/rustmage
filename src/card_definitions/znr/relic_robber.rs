pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::DamagedPlayer,
            token: Card::from_catalogue_id(9600),
            amount: AmountValue::Fixed(1),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
