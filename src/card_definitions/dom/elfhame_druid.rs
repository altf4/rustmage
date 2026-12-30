pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Green, 2),
            quality: &ManaQuality::restricted(ManaRestriction::KickedSpell),
        })]),
    ],
    ..CardRules::EMPTY
};
