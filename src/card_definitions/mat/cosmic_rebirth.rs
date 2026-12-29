pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[
            Instruction::ReturnGraveyardTargetsToHandOrBattlefield {
                maximum_mana_value: 3,
                bargain_only: false,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
