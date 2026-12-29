// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: CREATURE_KIND,
            amount: ActivationReductionAmount::ProviderPower,
            leave_one_mana: true,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
            },
        )],
    )],
    ..CardRules::EMPTY
};
