//! Target-dependent equip prices and the bearer as the source of a granted ability.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, generic},
        *,
    },
    engine::*,
};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(3)),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[
                Instruction::RememberCount(AmountValue::SourcePower),
                Instruction::affect_group(
                    BattlefieldGroup::Creatures(&[CreatureFilter {
                        other: true,
                        ..CreatureFilter::YOURS
                    }]),
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::MovedCount,
                        keywords: Keywords::TRAMPLE,
                    },
                ),
            ],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::DEFENDER),
            StaticAbilityFragment::AttachmentActivation {
                ability: 1,
                tap_attachment: false,
            },
        ],
    }],
    extras: &CardExtras {
        activation_target_reductions: &[(
            0,
            TargetActivationReduction {
                rule: TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(0)),
                },
                generic: 2,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn activate(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn select(g: &mut Game, id: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn equipment() -> Card {
    Card::from_name("Sorcerer's Wand").unwrap()
}

#[test]
fn affordable_equip_targets_use_current_color_including_a_concealed_front() {
    let _rules = fixture_rules::activate(&[(equipment(), &EQUIPMENT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let item = spawn(&mut g, p, equipment(), Zone::Battlefield);
        let colored = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let hidden = put(&mut g, p, "Hill Giant", Zone::Library);
        let manifest = put(&mut g, p, "Soul Summons", Zone::Hand);
        let mut low = g.clone();
        low.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut low, activate(item));
        cast(&mut g, manifest, None);
        settle(&mut g);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        act(&mut g, activate(item));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(colored),
            },
        );
        select(&mut g, hidden);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(item).attached_to, Some(g.object_ref(hidden)));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(g.keywords(hidden).contains(Keywords::DEFENDER));
        assert!(g.is_face_down(g.object_ref(hidden)));
    }
}

#[test]
fn granted_group_bonus_uses_nonnegative_current_or_last_bearer_power() {
    let _rules = fixture_rules::activate(&[(equipment(), &EQUIPMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let item = spawn(&mut g, p, equipment(), Zone::Battlefield);
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activate(item));
    select(&mut g, bearer);
    pay(&mut g);
    settle(&mut g);
    let grantor = g.object_ref(item);
    act(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 1,
        },
    );
    pay(&mut g);
    assert!(g.object_view(bearer).tapped);
    assert!(!g.object_view(item).tapped);
    for (growth, remove, want) in [(2, false, 7), (2, true, 7), (-6, true, 2), (-6, false, 2)] {
        let mut b = g.clone();
        b.state.objects[bearer as usize].growth.power = growth;
        if remove {
            b.move_object(bearer, Zone::Graveyard);
        }
        settle(&mut b);
        assert_eq!(stats(&b, other), (want, want));
        assert!(b.keywords(other).contains(Keywords::TRAMPLE));
        assert_eq!(stats(&b, enemy), (2, 2));
        assert!(!b.keywords(enemy).contains(Keywords::TRAMPLE));
        if !remove {
            assert!(!b.keywords(bearer).contains(Keywords::TRAMPLE));
        }
    }
}

#[test]
fn mana_grants_follow_exact_attachment_recipients_in_provider_order() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    let p = Player::P0;
    for width in [40, 171] {
        let mut game = scenario(p);
        let mut bearers = Vec::new();
        for _ in 0..width {
            let host = put(&mut game, p, "Bear Cub", Zone::Battlefield);
            let giver = put(&mut game, p.other(), "Lotus Ring", Zone::Battlefield);
            game.state.objects[giver as usize].attached_to = Some(game.object_ref(host));
            bearers.push((host, game.object_ref(giver)));
        }
        let first = bearers[0].0;
        let last = bearers[width - 1].1;
        for moved in [false, true] {
            if moved {
                game.state.objects[last.card as usize].attached_to = Some(game.object_ref(first));
            }
            Game::take_mana_grant_provider_rows();
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    for &(host, giver) in &bearers {
                        let actual = CharacteristicWorld::granted_mana(&game, host);
                        let rows = actual.iter().map(|grant| grant.source).collect::<Vec<_>>();
                        if moved && host == first {
                            assert_eq!(rows, [giver, last]);
                        } else if moved && giver == last {
                            assert!(rows.is_empty());
                        } else {
                            assert_eq!(rows, [giver]);
                        }
                    }
                })
            })
            .expect("unrelated attachments should not be visited per creature");
            assert!(Game::take_mana_grant_provider_rows() <= width);
        }
    }
}
