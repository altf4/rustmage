use super::*;

// Overload is a distinct priority action with its own payment and no targets.
// Reach it through the public name choice and keep the discount on both forks.
pub(super) fn exercise(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::NoncreatureNonlandCardName),
            ..CardExtras::EMPTY
        },
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NamedSpellReduction(2)],
        }],
        ..CardRules::EMPTY
    };
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
            &[Instruction::grow(Subject::Targets, 2, 0)],
        ),
        extras: &CardExtras {
            overload: Some(&OverloadSpec {
                mana: ManaCost::with_symbols(3, &[ChoiceColor::Red]),
                program: &[Instruction::grow_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    2,
                    0,
                )],
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Hill Giant", "Shock"])
        .rules("Hill Giant", &PROVIDER)
        .rules("Shock", &SPELL)
        .start(audit);
    let source = t.id("Hill Giant");
    let card = t.id("Shock");
    t.resolve("Hill Giant");
    assert_eq!(t.kind(), K::EntryValue);
    let choose = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage_core::CardName::from_name(name).unwrap()),
    };
    t.reject(choose("Hill Giant"));
    t.act(choose("Shock"));
    t.act(Action::AnnounceOverload {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    });
    assert_eq!(t.kind(), K::PayCosts);
    t.reject(Action::ChooseTarget {
        target: Target::Card(source),
    });
    t.finish_payment();
    let item = &t.game().state.stack[0];
    let receipt = item.cast.unwrap();
    assert!(item.targets.is_empty());
    assert_eq!(receipt.method, CastMethod::Overload);
    assert_eq!(receipt.payment.iter().sum::<u32>(), 2);
    t.pass();
    assert_eq!(t.game().stats(source).power, 5);
    assert_eq!(t.game().object_view(card).zone, Zone::Graveyard);
}
