// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::RIOT.union(Keywords::FLYING),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceCounterAtLeast {
            kind: CounterKind::PlusOne,
            minimum: 1,
        },
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
            TargetPlan::between(1, 2, TargetRule::Any),
            &[Instruction::DamageDivided {
                total: AmountValue::Fixed(2),
                remember_creatures: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
