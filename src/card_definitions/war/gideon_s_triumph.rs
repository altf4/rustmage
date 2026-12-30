const fn combatant_sacrifice(amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::SacrificeDeclaredCombatants,
        players: PlayerSet::Targeted,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(amount),
        optional_skip: None,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                    subtype: Some("Gideon"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                })),
                minimum: 1,
                skip: 2,
            },
            combatant_sacrifice(2),
            Instruction::Skip(1),
            combatant_sacrifice(1),
        ],
    ),
    ..CardRules::EMPTY
};
