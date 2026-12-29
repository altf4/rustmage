pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[Instruction::Untap(Subject::Source)],
    )],
    extras: &CardExtras {
        prototype: Some(Card(6954)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
