pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::ChangeForm {
            subject: Subject::Source,
            mode: AnimationTypeMode::AddCreature,
            spec: &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Bear"]),
                base: Some((4, 4)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: Some(colors::GREEN),
            base_size: None,
        }],
    )],
    ..CardRules::EMPTY
};
