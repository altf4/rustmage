const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

const WIZARD: Card = Card::from_catalogue_id(11157);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellTargetBundleTax {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            generic: 2,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::loyalty(-2),
        program: &[
            Instruction::create_tokens(WIZARD, 1),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
        ..LOYALTY
    }],
    ..CardRules::EMPTY
};
