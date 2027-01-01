pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::TargetControllerCopiesSpell { group: 0 }],
    )],
    ..CardRules::EMPTY
};
