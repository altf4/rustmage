// Direct typed behavior from the pinned Oracle and XMage sources.
const SPELL_MASTERY: AmountValue = AmountValue::Stat(StatValue::Count(
    CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND),
));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::IfAmountAtLeast {
                value: SPELL_MASTERY,
                minimum: 2,
                skip: 2,
            },
            Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::PlusOne, 2),
            ),
            Instruction::Skip(1),
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
        ],
    ),
    ..CardRules::EMPTY
};
