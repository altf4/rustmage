pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation(
                "Dinosaur",
            )),
        },
    )])],
    ..CardRules::EMPTY
};
