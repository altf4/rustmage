pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage {
                amount: AmountValue::ChosenX,
                mode: DamageMode::Record(DamageRecord::Creatures),
            },
            Instruction::RemoveKeywordsAndExileDamagedCreaturesIfTheyDie(Keywords::INDESTRUCTIBLE),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
