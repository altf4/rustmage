// Exile happens before the one simultaneous four-damage batch, then return under owner control.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::BlinkUntilEndStep { under_owner: true },
            Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
