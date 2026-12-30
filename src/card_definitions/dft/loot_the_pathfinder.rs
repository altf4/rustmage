// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::GREEN),
                &[Instruction::AddMana(ManaProduction::any_color(3))],
            )
        },
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::BLUE),
                &[Instruction::draw(3)],
            )
        },
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::RED),
                one(TargetRule::Any),
                &[Instruction::damage(3)],
            )
        },
    ],
    keywords: Keywords::HASTE
        .union(Keywords::VIGILANCE)
        .union(Keywords::DOUBLE_STRIKE),
    extras: &CardExtras {
        exhaust_mask: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
