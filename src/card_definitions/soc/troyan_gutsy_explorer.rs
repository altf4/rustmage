// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 0, 0, 1, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::SpellManaValueAtLeastOrX(5)),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
