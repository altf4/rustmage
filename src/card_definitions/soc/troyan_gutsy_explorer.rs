// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 0, 0, 1, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::SpellManaValueAtLeastOrX(5)),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
