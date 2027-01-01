const CAT_SOLDIER: Card = Card::from_catalogue_id(19703);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::CreateTokensAttacking {
            token: CAT_SOLDIER,
            amount: AmountValue::Fixed(1),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksCreature,
            &[Instruction::CreateTokensBlockingEventAttacker {
                token: CAT_SOLDIER,
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
