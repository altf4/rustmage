// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainLife(PlayerSet::Controller, 1),
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::LifeGainedThisTurn,
                power: -1,
                toughness: -1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
