const FOOD: Instruction = Instruction::create_tokens(Card::from_catalogue_id(5246), 1);
const MAKE_FOOD: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        tap: true,
        ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
    },
    &[FOOD],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[FOOD])],
    activated: &[
        MAKE_FOOD,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
                ..ActivationCost::TAP
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..MAKE_FOOD
        },
    ],
    ..CardRules::EMPTY
};
