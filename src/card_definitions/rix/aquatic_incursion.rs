// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5576),
        2,
    )])],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Merfolk"),
        }),
        program: &[Instruction::cannot_be_blocked(Subject::Targets)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
