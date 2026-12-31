// Direct typed behavior from the pinned Oracle and XMage sources.
const SPELL_MASTERY: AmountValue = AmountValue::Stat(StatValue::Count(
    CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND),
));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DESTROY,
            Instruction::IfAmountAtLeast {
                value: SPELL_MASTERY,
                minimum: 2,
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
