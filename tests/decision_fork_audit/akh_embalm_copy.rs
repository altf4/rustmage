//! An embalmed token reaches the ordinary public EntryCopy decision.

use super::*;

#[test]
fn akh_embalmed_entry_copy_replays_creation_origin_and_copiable_exceptions() {
    const VIZIER: CardRules = CardRules {
        effect: Effect::Creature(0, 0),
        extras: &CardExtras {
            entry_copy: Some(EntryCopySpec {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                optional: true,
            }),
            entry_copy_options: Some(&EntryCopyOptions {
                source: EntryCopySource::BattlefieldWithEmbalmExceptions,
                ..EntryCopyOptions::DEFAULT
            }),
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            guard: ActivationGuard::Always,
            cycling: false,
            cost: ActivationCost {
                generic: 3,
                colored: [0, 2, 0, 0, 0, 0],
                mana_component: true,
                exile_self: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEmbalmedSourceCopy],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
        }],
        ..CardRules::EMPTY
    };
    const DONOR: CardRules = opener(10, 10);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Mirror Image", "Gigantosaurus"])
        .rules("Mirror Image", &VIZIER)
        .rules("Gigantosaurus", &DONOR)
        .start(&mut audit);
    let card = t.id("Mirror Image");
    let donor = t.id("Gigantosaurus");

    t.cast("Mirror Image", None);
    t.pass();
    assert_eq!(t.kind(), K::EntryCopy);
    assert!(!t.game().observe(P0).entry_copy.unwrap().embalmed);
    t.act(Action::ChooseEntryCopy { object: None });
    assert_eq!(t.game().object_view(card).zone, Zone::Graveyard);

    t.act(Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    });
    t.finish_payment();
    assert_eq!(t.game().object_view(card).zone, Zone::Exile);
    t.pass();
    assert_eq!(t.kind(), K::EntryCopy);
    assert!(t.game().observe(P0).entry_copy.unwrap().embalmed);
    let object = Some(t.game().object_ref(donor));
    t.act(Action::ChooseEntryCopy { object });
    let token = t.game().controlled_token_ids(P0).next().unwrap();
    let view = t.game().object_view(token);
    assert!(view.has_subtype("Zombie"));
    assert_eq!(view.colors, 1 << ChoiceColor::White.index());
    assert_eq!(t.game().object_mana_value(token), 0);
    drop(t);
    audit.check(&[K::EntryCopy]);
}
