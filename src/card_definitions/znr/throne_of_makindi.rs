pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 1)),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(2),
                quality: &ManaQuality::restricted(ManaRestriction::KickedSpell),
            })],
        ),
    ],
    ..CardRules::EMPTY
};
