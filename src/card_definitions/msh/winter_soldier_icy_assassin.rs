// Direct typed behavior from complete pinned Oracle and XMage sources.
const BONUS: ScalingModifier = ScalingModifier::source(StatValue::SourceEquipmentCount, 2, 0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::White, ChoiceColor::Black],
            )),
            &[Instruction::ReturnSourceWithCounterAndEquipment(
                CounterKind::Finality,
            )],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
