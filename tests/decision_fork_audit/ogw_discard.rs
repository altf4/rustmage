use super::*;
use rustmage_core::cards::authored::one;

const COUNTER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardManaValue { value: None },
                ..AdditionalCost::DISCARD
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::SPELL,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ActivationNonmanaX, Instruction::Counter],
    )],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Hill Giant", "Grizzly Bears", "Negate"])
        .rules("Hill Giant", &COUNTER)
        .start(audit);
    t.resolve("Hill Giant");
    t.cast("Grizzly Bears", None);
    let spell = t.id("Grizzly Bears");
    let payment = t.id("Negate");
    t.announce_ability("Hill Giant", 0);
    t.reject(Action::ChooseX { value: 3 });
    t.act(Action::ChooseX { value: 2 });
    t.act(Action::ChooseTarget {
        target: Target::Spell(spell),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.pay();
    t.act(Action::ChooseCastCost { clause: 1 });
    t.act(Action::ChooseAdditionalCost {
        object: t.game().object_ref(payment),
    });
    t.pass();
    assert_eq!(t.game().object_view(spell).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(payment).zone, Zone::Graveyard);
}
