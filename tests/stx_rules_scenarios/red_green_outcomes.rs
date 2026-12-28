//! Resolution cohorts use actual moves, public card colors, and nontargeting choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ELIGIBLE: u8 = 1 | 64;

const KEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: ELIGIBLE,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::DestroyKindsExceptRemembered(ELIGIBLE as u16),
        ],
    ),
    ..CardRules::EMPTY
};

const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 5,
        }),
        &[
            Instruction::ExileTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::DrakeToken),
        ],
    ),
    ..CardRules::EMPTY
};

const STUDIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(4),
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::DrakeToken,
                amount: AmountValue::MilledCardKinds {
                    any: 2,
                    excluded: 0,
                },
                tapped: false,
            },
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardsOfColor(ChoiceColor::Blue),
            ),
            Instruction::DamagePlayersScaled(
                PlayerSet::Opponent,
                AmountValue::MilledCardsOfColor(ChoiceColor::Red),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

const HIT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::AnyNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[],
    }],
    ..CardRules::EMPTY
};

fn drakes(g: &Game, p: Player) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card == Card::DrakeToken
        })
        .count()
}

#[test]
fn a_mandatory_nontargeting_union_can_spare_an_opposing_protected_permanent() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &KEEP)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 5);
    g.state.objects[enemy as usize].gained_keywords = Keywords::HEXPROOF;
    let rock = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for wrong in [land, rock] {
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    reject(&mut g, Action::ChooseOptional { accept: false });
    for spared in [enemy, walker] {
        let mut branch = g.clone();
        let object = branch.object_ref(spared);
        act(&mut branch, Action::ChooseEffectObject { object });
        settle(&mut branch);
        for id in [own, enemy, walker] {
            assert_eq!(
                branch.object_view(id).zone,
                if id == spared {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(branch.object_view(rock).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(land).zone, Zone::Battlefield);
    }
}

#[test]
fn actual_exiled_targets_including_tokens_reward_their_previous_controllers() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let owned = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let departed = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let token = game.create_token_batch_capture(p, Card::DrakeToken, 1, false, None, true)[0].card;
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for target in [owned, enemy, token, departed] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    game.move_object(departed, Zone::Hand);
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let pass = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        settle(branch);
        assert_eq!(branch.object_view(owned).zone, Zone::Exile);
        assert_eq!(branch.object_view(enemy).zone, Zone::Exile);
        assert_eq!(branch.object_view(departed).zone, Zone::Hand);
        assert_eq!(drakes(branch, p), 2);
        assert_eq!(drakes(branch, p.other()), 1);
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(drakes(&indexed, p), 1);
    assert_eq!(indexed.object_view(owned).zone, Zone::Battlefield);
}

#[test]
fn one_multicolor_exile_counts_for_each_color_and_deals_aggregate_damage() {
    let source = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(Card::Divination, &STUDIES), (source, &HIT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let witness = spawn(&mut g, p, source, Zone::Battlefield);
    let top = ["Mountain", "Galvanic Iteration", "Shock", "Negate"]
        .map(|name| put(&mut g, p, name, Zone::Library));
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(top.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(drakes(&g, p), 1);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let hits = g
        .state
        .stack
        .iter()
        .filter(|packet| packet.source.is_some_and(|source| source.id == witness))
        .collect::<Vec<_>>();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].damage_event.unwrap().amount, 2);
    settle(&mut g);
}
