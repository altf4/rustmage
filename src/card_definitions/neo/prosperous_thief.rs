pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Blue],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Ninja", "Rogue"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};
