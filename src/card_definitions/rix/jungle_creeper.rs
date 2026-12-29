// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Black, ChoiceColor::Green],
        )),
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
