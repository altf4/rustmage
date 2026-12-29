// Direct typed behavior from the pinned Oracle and XMage sources.
const WHITE_AND_BLUE: u8 = 0b00011;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::ReduceColoredSpellCostsThisTurn {
            colors: WHITE_AND_BLUE,
            amount: AmountValue::LifeGainedThisTurn,
        }])
    }],
    ..CardRules::EMPTY
};
