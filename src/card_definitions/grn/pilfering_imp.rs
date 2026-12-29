const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealHandDiscard {
            excluded_kinds: LAND_KIND,
        }],
        sorcery: true,
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
