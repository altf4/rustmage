pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue]))
            },
            one(TargetRule::PLAYER),
            &[Instruction::mill(PlayerSet::Targeted, 3)],
        ),
    ],
    ..CardRules::EMPTY
};
