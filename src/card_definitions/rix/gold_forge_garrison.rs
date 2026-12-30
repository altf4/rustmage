// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::any_color(2))]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12305),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
