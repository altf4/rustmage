// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ChangeForm {
            subject: Subject::Targets,
            mode: AnimationTypeMode::PreserveCardTypes,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Fractal"]),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: Some(colors::BLUE | colors::GREEN),
            base_size: Some(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(1),
            ])),
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
