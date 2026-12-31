pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[
            Instruction::RETURN_TO_HAND_REMEMBERING_MANA_VALUE,
            Instruction::damage_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                AmountValue::MovedCount,
            ),
            Instruction::ExileResolvingSpell,
        ],
    ),

    ..CardRules::EMPTY
};
