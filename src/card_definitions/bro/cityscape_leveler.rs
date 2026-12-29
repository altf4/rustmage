pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
        program: &[
            Instruction::DESTROY,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(6972),
                amount: AmountValue::Fixed(1),
                tapped: true,
            },
        ],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 8,
        colored: [0, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
